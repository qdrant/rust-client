use crate::qdrant::Dbsf;

#[must_use]
#[derive(Clone)]
pub struct DbsfBuilder {
    /// Weights for each prefetch source.
    /// Normalized scores of each prefetch are multiplied by its weight before being summed.
    /// Higher weight gives more influence on the final ranking.
    /// If not specified, all prefetches are weighted equally.
    pub(crate) weights: Option<Vec<f32>>,
}

impl DbsfBuilder {
    /// Create a new DbsfBuilder with default values (all prefetches weighted equally).
    ///
    /// # Examples
    ///
    /// ```
    /// use qdrant_client::qdrant::DbsfBuilder;
    ///
    /// let dbsf = DbsfBuilder::new().build();
    /// ```
    pub fn new() -> Self {
        Self::create_empty()
    }

    /// Create a new DbsfBuilder with the given weights.
    ///
    /// # Examples
    ///
    /// ```
    /// use qdrant_client::qdrant::DbsfBuilder;
    ///
    /// let dbsf = DbsfBuilder::with_weights(vec![3.0, 1.0]).build();
    /// ```
    pub fn with_weights(weights: impl Into<Vec<f32>>) -> Self {
        Self::new().weights(weights)
    }

    /// Weights for each prefetch source.
    /// Normalized scores of each prefetch are multiplied by its weight before being summed.
    /// Higher weight gives more influence on the final ranking.
    /// If not specified, all prefetches are weighted equally.
    /// The number of weights should match the number of prefetches. Weights must be non-negative.
    pub fn weights(self, value: impl Into<Vec<f32>>) -> Self {
        let mut new = self;
        new.weights = Option::Some(value.into());
        new
    }

    pub fn build(self) -> Dbsf {
        Dbsf {
            weights: self.weights.unwrap_or_default(),
        }
    }

    /// Create an empty builder, with all fields set to `None`.
    fn create_empty() -> Self {
        Self {
            weights: core::default::Default::default(),
        }
    }
}

impl From<DbsfBuilder> for Dbsf {
    fn from(value: DbsfBuilder) -> Self {
        value.build()
    }
}

impl Default for DbsfBuilder {
    fn default() -> Self {
        Self::create_empty()
    }
}
