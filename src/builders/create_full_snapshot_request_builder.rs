use crate::qdrant::CreateFullSnapshotRequest;

/// Builder for [`CreateFullSnapshotRequest`], to create a snapshot of the whole node.
#[must_use]
#[derive(Clone, Default)]
pub struct CreateFullSnapshotRequestBuilder {
    /// Wait until the snapshot is created? Default is true.
    pub(crate) wait: Option<bool>,
}

impl CreateFullSnapshotRequestBuilder {
    /// Create a new builder with default values.
    ///
    /// # Examples
    ///
    /// ```
    /// use qdrant_client::qdrant::CreateFullSnapshotRequestBuilder;
    ///
    /// let request = CreateFullSnapshotRequestBuilder::new().wait(false).build();
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Wait until the snapshot is created? Default is true.
    /// If false, the snapshot is created in the background and the response has no snapshot
    /// description.
    pub fn wait(self, value: bool) -> Self {
        let mut new = self;
        new.wait = Some(value);
        new
    }

    /// Builds the desired type. Can often be omitted.
    pub fn build(self) -> CreateFullSnapshotRequest {
        CreateFullSnapshotRequest { wait: self.wait }
    }
}

impl From<CreateFullSnapshotRequestBuilder> for CreateFullSnapshotRequest {
    fn from(value: CreateFullSnapshotRequestBuilder) -> Self {
        value.build()
    }
}
