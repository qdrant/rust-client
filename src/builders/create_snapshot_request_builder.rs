use crate::qdrant::CreateSnapshotRequest;

/// Builder for [`CreateSnapshotRequest`], to create a snapshot of a collection.
#[must_use]
#[derive(Clone)]
pub struct CreateSnapshotRequestBuilder {
    /// Name of the collection
    pub(crate) collection_name: String,
    /// Wait until the snapshot is created? Default is true.
    pub(crate) wait: Option<bool>,
}

impl CreateSnapshotRequestBuilder {
    /// Create a new builder for a snapshot of the given collection.
    ///
    /// # Examples
    ///
    /// ```
    /// use qdrant_client::qdrant::CreateSnapshotRequestBuilder;
    ///
    /// let request = CreateSnapshotRequestBuilder::new("my_collection").wait(false).build();
    /// ```
    pub fn new(collection_name: impl Into<String>) -> Self {
        Self {
            collection_name: collection_name.into(),
            wait: None,
        }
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
    pub fn build(self) -> CreateSnapshotRequest {
        CreateSnapshotRequest {
            collection_name: self.collection_name,
            wait: self.wait,
        }
    }
}

impl From<CreateSnapshotRequestBuilder> for CreateSnapshotRequest {
    fn from(value: CreateSnapshotRequestBuilder) -> Self {
        value.build()
    }
}
