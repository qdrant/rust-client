use std::future::Future;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

use parking_lot::RwLock;
use tonic::transport::{Channel, ClientTlsConfig, Uri};
use tonic::{Code, Status};

pub struct ChannelPool {
    channels: RwLock<Vec<Option<Channel>>>,
    /// Counts how many times channels are used
    /// Used for selecting the next channel in a round-robin way.
    counter: AtomicUsize,
    uri: Uri,
    grpc_timeout: Duration,
    connection_timeout: Duration,
    keep_alive_interval: Option<Duration>,
    keep_alive_while_idle: bool,
    pool_size: usize,
}

impl ChannelPool {
    pub fn new(
        uri: Uri,
        grpc_timeout: Duration,
        connection_timeout: Duration,
        keep_alive_interval: Option<Duration>,
        keep_alive_while_idle: bool,
        mut pool_size: usize,
    ) -> Self {
        // Ensure `pool_size` is always >= 1
        pool_size = std::cmp::max(pool_size, 1);

        Self {
            channels: RwLock::new(vec![None; pool_size]),
            counter: AtomicUsize::new(0),
            uri,
            grpc_timeout,
            connection_timeout,
            keep_alive_interval,
            keep_alive_while_idle,
            pool_size,
        }
    }

    /// Creates a new channel at the given index. If one already exists, it will be dropped and replaced.
    async fn make_channel(&self, channel_index: usize) -> Result<Channel, Status> {
        let tls = match self.uri.scheme_str() {
            None => false,
            Some(schema) => match schema {
                "http" => false,
                "https" => true,
                _ => {
                    return Err(Status::invalid_argument(format!(
                        "Unsupported schema: {schema}"
                    )))
                }
            },
        };

        let rust_client_version = env!("CARGO_PKG_VERSION").to_string();
        let version_info = format!("rust-client/{rust_client_version}");

        let mut endpoint = Channel::builder(self.uri.clone())
            .timeout(self.grpc_timeout)
            .connect_timeout(self.connection_timeout)
            .keep_alive_while_idle(self.keep_alive_while_idle)
            .user_agent(version_info)
            .expect("Version info should be a valid header value");

        // Without an interval hyper sends no HTTP/2 pings at all, and
        // `keep_alive_while_idle` alone has no effect.
        if let Some(interval) = self.keep_alive_interval {
            endpoint = endpoint.http2_keep_alive_interval(interval);
        }

        let endpoint = if tls {
            let tls_config = ClientTlsConfig::new().with_native_roots();
            endpoint
                .tls_config(tls_config)
                .map_err(|e| Status::internal(format!("Failed to create TLS config: {e}")))?
        } else {
            endpoint
        };

        let new_channel = endpoint
            .connect()
            .await
            .map_err(|e| Status::internal(format!("Failed to connect to {}: {:?}", self.uri, e)))?;

        let mut pool_channels = self.channels.write();
        pool_channels[channel_index] = Some(new_channel.clone());
        Ok(new_channel)
    }

    /// Returns a channel from the pool. If `pool_size` > 1, calls will return different channels in a round-robin way.
    /// Otherwise, the same channel is returned each time.
    async fn get_channel(&self) -> Result<(Channel, usize), Status> {
        let channel_index = self.next_channel_index();

        if let Some(channel) = self
            .channels
            .read()
            .get(channel_index)
            .and_then(|i| i.as_ref())
        {
            return Ok((channel.clone(), channel_index));
        }

        Ok((self.make_channel(channel_index).await?, channel_index))
    }

    /// Drops the channel at the given index.
    fn drop_channel(&self, idx: usize) {
        let mut channel = self.channels.write();
        channel[idx] = None;
    }

    // Allow to retry request if channel is broken
    pub async fn with_channel<T, O: Future<Output = Result<T, Status>>>(
        &self,
        f: impl Fn(Channel) -> O,
        allow_retry: bool,
    ) -> Result<T, Status> {
        let (channel, channel_index) = self.get_channel().await?;

        let result: Result<T, Status> = f(channel).await;

        // Reconnect on failure to handle the case with domain name change.
        match result {
            Ok(res) => Ok(res),
            Err(err) => match err.code() {
                Code::Internal | Code::Unavailable | Code::Cancelled | Code::Unknown => {
                    // A timed out request already used its whole timeout, don't send it again.
                    if allow_retry && !is_timeout(&err) {
                        // Recreate the channel at the same index when reconnecting.
                        let channel = self.make_channel(channel_index).await?;
                        Ok(f(channel).await?)
                    } else {
                        // If retries aren't allowed or the request timed out, delete the channel
                        // so it will be recreated the next time it's used.
                        self.drop_channel(channel_index);
                        Err(err)
                    }
                }
                _ => Err(err)?,
            },
        }
    }

    /// Returns `true` if multiple connections being used.
    #[inline]
    fn is_connection_pooling_enabled(&self) -> bool {
        self.pool_size > 1
    }

    /// Returns the index for the next channel to use.
    fn next_channel_index(&self) -> usize {
        if self.is_connection_pooling_enabled() {
            self.counter
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                % self.pool_size
        } else {
            0
        }
    }
}

/// tonic reports an expired client side timeout as `Code::Cancelled` with a `TimeoutExpired` source.
fn is_timeout(err: &Status) -> bool {
    std::iter::successors(std::error::Error::source(err), |e| e.source())
        .any(|e| e.is::<tonic::TimeoutExpired>())
}

// The future returned by get_channel needs to be Send so that the client can be
// used by external async functions.
#[test]
fn require_get_channel_fn_to_be_send() {
    fn require_send<T: Send>(_t: T) {}
    require_send(async {
        ChannelPool::new(
            Uri::from_static(""),
            Duration::from_millis(0),
            Duration::from_millis(0),
            None,
            false,
            2,
        )
        .get_channel()
        .await
        .expect("get channel should not error");
    });
}

#[cfg(test)]
mod test {
    use std::sync::atomic::Ordering;
    use std::sync::Arc;

    use tokio::net::TcpListener;

    use super::*;
    use crate::qdrant::qdrant_client::QdrantClient;
    use crate::qdrant::HealthCheckRequest;

    #[tokio::test]
    async fn test_timed_out_request_is_not_resent() {
        // Accept connections but never answer, so every request runs into the timeout
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let uri = format!("http://{}", listener.local_addr().unwrap());
        let connections = Arc::new(AtomicUsize::new(0));
        let accepted = connections.clone();
        tokio::spawn(async move {
            let mut sockets = Vec::new();
            while let Ok((socket, _)) = listener.accept().await {
                accepted.fetch_add(1, Ordering::Relaxed);
                sockets.push(socket);
            }
        });

        let pool = ChannelPool::new(
            uri.parse().unwrap(),
            Duration::from_millis(200),
            Duration::from_secs(1),
            None,
            false,
            1,
        );
        let err = pool
            .with_channel(
                |channel| async move {
                    QdrantClient::new(channel)
                        .health_check(HealthCheckRequest {})
                        .await
                },
                true,
            )
            .await
            .unwrap_err();

        assert_eq!(err.code(), Code::Cancelled);
        assert_eq!(connections.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn test_channel_counter() {
        let channel = ChannelPool::new(
            Uri::from_static("http://localhost:6444"),
            Duration::default(),
            Duration::default(),
            None,
            false,
            5,
        );

        assert_eq!(channel.next_channel_index(), 0);
        assert_eq!(channel.next_channel_index(), 1);
        assert_eq!(channel.next_channel_index(), 2);
        assert_eq!(channel.next_channel_index(), 3);
        assert_eq!(channel.next_channel_index(), 4);
        assert_eq!(channel.next_channel_index(), 0);
        assert_eq!(channel.next_channel_index(), 1);

        assert_eq!(channel.channels.read().len(), 5);
    }
}
