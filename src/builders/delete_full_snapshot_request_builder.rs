use crate::qdrant::DeleteFullSnapshotRequest;

/// Builder for [`DeleteFullSnapshotRequest`], to delete a full snapshot of the node.
#[must_use]
#[derive(Clone)]
pub struct DeleteFullSnapshotRequestBuilder {
    /// Name of the full snapshot
    pub(crate) snapshot_name: String,
    /// Wait until the snapshot is deleted? Default is true.
    pub(crate) wait: Option<bool>,
}

impl DeleteFullSnapshotRequestBuilder {
    /// Create a new builder to delete the full snapshot with the given name.
    ///
    /// # Examples
    ///
    /// ```
    /// use qdrant_client::qdrant::DeleteFullSnapshotRequestBuilder;
    ///
    /// let request = DeleteFullSnapshotRequestBuilder::new("snapshot_name").wait(false).build();
    /// ```
    pub fn new(snapshot_name: impl Into<String>) -> Self {
        Self {
            snapshot_name: snapshot_name.into(),
            wait: None,
        }
    }

    /// Wait until the snapshot is deleted? Default is true.
    /// If false, the snapshot is deleted in the background.
    pub fn wait(self, value: bool) -> Self {
        let mut new = self;
        new.wait = Some(value);
        new
    }

    /// Builds the desired type. Can often be omitted.
    pub fn build(self) -> DeleteFullSnapshotRequest {
        DeleteFullSnapshotRequest {
            snapshot_name: self.snapshot_name,
            wait: self.wait,
        }
    }
}

impl From<DeleteFullSnapshotRequestBuilder> for DeleteFullSnapshotRequest {
    fn from(value: DeleteFullSnapshotRequestBuilder) -> Self {
        value.build()
    }
}
