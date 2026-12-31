use tonic::metadata::MetadataKey;
use tonic::service::Interceptor;
use tonic::{Request, Status};

/// Header name used for API key / token authentication.
pub const API_KEY_HEADER: &str = "api-key";

pub struct MetadataInterceptor {
    api_key: Option<String>,
    custom_headers: Vec<(String, String)>,
}

impl MetadataInterceptor {
    pub fn new(api_key: Option<String>, custom_headers: Vec<(String, String)>) -> Self {
        Self {
            api_key,
            custom_headers,
        }
    }
}

impl Interceptor for MetadataInterceptor {
    fn call(&mut self, mut req: Request<()>) -> anyhow::Result<Request<()>, Status> {
        if let Some(api_key) = &self.api_key {
            req.metadata_mut().insert(
                API_KEY_HEADER,
                api_key.parse().map_err(|_| {
                    Status::invalid_argument(format!("Malformed API key or token: {api_key}"))
                })?,
            );
        }
        for (key, value) in &self.custom_headers {
            let key = MetadataKey::from_bytes(key.as_bytes())
                .map_err(|_| Status::invalid_argument(format!("Malformed header name: {key}")))?;
            let value = value.parse().map_err(|_| {
                Status::invalid_argument(format!("Malformed header value for {key}: {value}"))
            })?;
            req.metadata_mut().append(key, value);
        }
        Ok(req)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_custom_headers_preserve_all_values() {
        let mut interceptor = MetadataInterceptor::new(
            None,
            vec![
                ("x-custom".to_string(), "first".to_string()),
                ("x-custom".to_string(), "second".to_string()),
            ],
        );

        let req = interceptor.call(Request::new(())).unwrap();
        let values: Vec<&str> = req
            .metadata()
            .get_all("x-custom")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();

        assert_eq!(values, vec!["first", "second"]);
    }

    #[test]
    fn mixed_case_duplicate_custom_headers_preserve_all_values() {
        let mut interceptor = MetadataInterceptor::new(
            None,
            vec![
                ("X-Custom-Id".to_string(), "val1".to_string()),
                ("x-custom-id".to_string(), "val2".to_string()),
            ],
        );

        let req = interceptor.call(Request::new(())).unwrap();
        let values: Vec<&str> = req
            .metadata()
            .get_all("x-custom-id")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();

        assert_eq!(values, vec!["val1", "val2"]);
    }

    #[test]
    fn empty_custom_headers_and_api_key_work() {
        let mut interceptor = MetadataInterceptor::new(Some("secret-key".to_string()), vec![]);
        let req = interceptor.call(Request::new(())).unwrap();
        assert_eq!(
            req.metadata()
                .get(API_KEY_HEADER)
                .unwrap()
                .to_str()
                .unwrap(),
            "secret-key"
        );
    }

    #[test]
    fn invalid_custom_header_name_is_rejected() {
        let mut interceptor = MetadataInterceptor::new(
            None,
            vec![("invalid header name".to_string(), "val".to_string())],
        );
        assert!(interceptor.call(Request::new(())).is_err());
    }
}
