use crate::grpc_macros::convert_option;
use crate::qdrant::*;

#[must_use]
#[derive(Clone)]
pub struct QueryBatchPointsBuilder {
    pub(crate) collection_name: Option<String>,
    pub(crate) query_points: Option<Vec<QueryPoints>>,
    /// Options for specifying read consistency guarantees
    read_consistency: Option<read_consistency::Value>,
    /// If set, overrides global timeout setting for this request. Unit is seconds.
    pub(crate) timeout: Option<Option<u64>>,
    /// What to do if one of the queries in the batch fails. Default: `FailBatch`
    pub(crate) on_error: Option<Option<i32>>,
}

impl QueryBatchPointsBuilder {
    pub fn collection_name(self, value: String) -> Self {
        let mut new = self;
        new.collection_name = Option::Some(value);
        new
    }
    pub fn query_points(self, value: Vec<QueryPoints>) -> Self {
        let mut new = self;
        new.query_points = Option::Some(value);
        new
    }
    /// Options for specifying read consistency guarantees
    pub fn read_consistency<VALUE: core::convert::Into<read_consistency::Value>>(
        self,
        value: VALUE,
    ) -> Self {
        let mut new = self;
        new.read_consistency = Option::Some(value.into());
        new
    }
    /// If set, overrides global timeout setting for this request. Unit is seconds.
    pub fn timeout(self, value: u64) -> Self {
        let mut new = self;
        new.timeout = Option::Some(Option::Some(value));
        new
    }

    /// What to do if one of the queries in the batch fails. Default: [`BatchErrorMode::FailBatch`].
    ///
    /// With [`BatchErrorMode::FailQuery`], an error caused by a query itself (e.g. a referenced
    /// point is not found) fails only that query: its [`BatchResult::error`] is set and the other
    /// queries are executed normally. Errors not related to a specific query (e.g. timeout,
    /// unavailable shards, strict mode) still fail the whole batch.
    pub fn on_error<VALUE: core::convert::Into<i32>>(self, value: VALUE) -> Self {
        let mut new = self;
        new.on_error = Option::Some(Option::Some(value.into()));
        new
    }

    fn build_inner(self) -> Result<QueryBatchPoints, QueryBatchPointsBuilderError> {
        Ok(QueryBatchPoints {
            collection_name: match self.collection_name {
                Some(value) => value,
                None => {
                    return Result::Err(core::convert::Into::into(
                        ::derive_builder::UninitializedFieldError::from("collection_name"),
                    ));
                }
            },
            query_points: match self.query_points {
                Some(value) => value,
                None => {
                    return Result::Err(core::convert::Into::into(
                        ::derive_builder::UninitializedFieldError::from("query_points"),
                    ));
                }
            },
            read_consistency: { convert_option(&self.read_consistency) },
            timeout: self.timeout.unwrap_or_default(),
            on_error: self.on_error.unwrap_or_default(),
        })
    }
    /// Create an empty builder, with all fields set to `None` or `PhantomData`.
    fn create_empty() -> Self {
        Self {
            collection_name: core::default::Default::default(),
            query_points: core::default::Default::default(),
            read_consistency: core::default::Default::default(),
            timeout: core::default::Default::default(),
            on_error: core::default::Default::default(),
        }
    }
}

impl From<QueryBatchPointsBuilder> for QueryBatchPoints {
    fn from(value: QueryBatchPointsBuilder) -> Self {
        value.build_inner().unwrap_or_else(|_| {
            panic!(
                "Failed to convert {0} to {1}",
                "QueryBatchPointsBuilder", "QueryBatchPoints"
            )
        })
    }
}

impl QueryBatchPointsBuilder {
    /// Builds the desired type. Can often be omitted.
    pub fn build(self) -> QueryBatchPoints {
        self.build_inner().unwrap_or_else(|_| {
            panic!(
                "Failed to build {0} into {1}",
                "QueryBatchPointsBuilder", "QueryBatchPoints"
            )
        })
    }
}

impl QueryBatchPointsBuilder {
    pub(crate) fn empty() -> Self {
        Self::create_empty()
    }
}

/// Error type for QueryBatchPointsBuilder
#[non_exhaustive]
#[derive(Debug)]
pub enum QueryBatchPointsBuilderError {
    /// Uninitialized field
    UninitializedField(&'static str),
    /// Custom validation error
    ValidationError(String),
}

// Implementing the Display trait for better error messages
impl std::fmt::Display for QueryBatchPointsBuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::UninitializedField(field) => {
                write!(f, "`{field}` must be initialized")
            }
            Self::ValidationError(error) => write!(f, "{error}"),
        }
    }
}

// Implementing the Error trait
impl std::error::Error for QueryBatchPointsBuilderError {}

// Implementing From trait for conversion from UninitializedFieldError
impl From<derive_builder::UninitializedFieldError> for QueryBatchPointsBuilderError {
    fn from(error: derive_builder::UninitializedFieldError) -> Self {
        Self::UninitializedField(error.field_name())
    }
}

// Implementing From trait for conversion from String
impl From<String> for QueryBatchPointsBuilderError {
    fn from(error: String) -> Self {
        Self::ValidationError(error)
    }
}
