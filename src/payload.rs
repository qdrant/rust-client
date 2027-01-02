use std::collections::HashMap;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::qdrant::{GeoPoint, Struct, Value};
#[cfg(feature = "serde")]
use crate::QdrantError;

/// Point payload
///
/// A JSON-like object that can be attached to points. With payloads you can store any kind of
/// information along with your points. Qdrant provides comprehensive ways to filter on payload
/// values during vector search.
///
/// Payload documentation: <https://qdrant.tech/documentation/concepts/payload/>
///
/// # Serde
///
/// <small><em>Requires `serde` feature</em></small>
///
/// [Serde JSON](serde_json) types can be converted to and from [`Payload`]. Note that a valid
/// payload must be a JSON object, and not another JSON type.
///
/// Convert a JSON [`Value`](serde_json::Value) to and from [`Payload`]:
///
/// ```rust
///# use qdrant_client::Payload;
/// use serde_json::{Value, json};
///
/// let value = json!({
///     "city": "Berlin",
/// });
///
/// let payload = Payload::try_from(value).expect("not a JSON object");
/// let value = Value::from(payload);
/// ```
///
/// If the above value is not a JSON object, a [`QdrantError::JsonToPayload`](crate::QdrantError::JsonToPayload) error is returned.
///
/// Convert a JSON object ([`Map<String, Value>`](serde_json::Map)) to and from from [`Payload`]:
///
/// ```rust
///# use qdrant_client::Payload;
/// use serde_json::{Map, Value};
///
/// let mut object = Map::new();
/// object.insert("city".to_string(), "Berlin".into());
///
/// let payload = Payload::from(object);
/// let object = Map::from(payload);
/// ```
#[derive(Clone, PartialEq, Debug, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Payload(pub(crate) HashMap<String, Value>);

impl Payload {
    /// Construct a new empty payload object
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    /// Construct a new empty payload object with at least the specified capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self(HashMap::with_capacity(capacity))
    }

    /// Insert a payload value at the given key, replacing any existing value
    pub fn insert(&mut self, key: impl ToString, val: impl Into<Value>) {
        self.0.insert(key.to_string(), val.into());
    }

    /// Deserializes the payload directly into `T`. This requires `T` to implement `serde::Deserialize`.
    /// Returns an error if `T` and the payload have a different structure.
    ///
    /// ```rust
    /// use qdrant_client::Payload;
    /// use serde_json::json;
    /// use serde::Deserialize;
    ///
    /// #[derive(Deserialize)]
    /// struct MyData {
    ///     value1: String,
    ///     value2: u32,
    /// }
    ///
    /// let payload: Payload = json!({
    ///     "value1": "Qdrant",
    ///     "value2": 42,
    /// })
    /// .try_into()
    /// .unwrap();
    ///
    /// let parsed: MyData = payload.deserialize().unwrap();
    /// assert_eq!(parsed.value1, "Qdrant");
    /// assert_eq!(parsed.value2, 42);
    /// ```
    #[cfg(feature = "serde")]
    pub fn deserialize<T: serde::de::DeserializeOwned>(self) -> Result<T, QdrantError> {
        Ok(T::deserialize(Value::from(self))?)
    }
}

impl From<HashMap<String, Value>> for Payload {
    #[inline]
    fn from(payload: HashMap<String, Value>) -> Self {
        Self(payload)
    }
}

impl From<HashMap<&str, Value>> for Payload {
    #[inline]
    fn from(payload: HashMap<&str, Value>) -> Self {
        Self(
            payload
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }
}

impl From<Payload> for HashMap<String, Value> {
    #[inline]
    fn from(payload: Payload) -> Self {
        payload.0
    }
}

#[cfg(feature = "serde")]
impl From<Payload> for serde_json::Value {
    #[inline]
    fn from(value: Payload) -> serde_json::Value {
        serde_json::Value::Object(value.into())
    }
}

#[cfg(feature = "serde")]
impl From<Payload> for serde_json::Map<String, serde_json::Value> {
    #[inline]
    fn from(value: Payload) -> serde_json::Map<String, serde_json::Value> {
        value
            .0
            .into_iter()
            .map(|(k, v)| (k, v.into()))
            .collect::<serde_json::Map<String, serde_json::Value>>()
    }
}

#[cfg(feature = "serde")]
impl TryFrom<serde_json::Value> for Payload {
    type Error = crate::QdrantError;

    /// Convert JSON object into payload
    ///
    /// The JSON value must be a valid object. A JSON object of type
    /// [`Map<String, Value>`](serde_json::Map) can be converted without errors using
    /// [`Payload::from`].
    ///
    /// # Errors
    ///
    /// Returns an [`QdrantError::JsonToPayload`](crate::QdrantError::JsonToPayload) error if the
    /// value is not an object.
    #[inline]
    fn try_from(value: serde_json::Value) -> Result<Self, Self::Error> {
        if let serde_json::Value::Object(object) = value {
            Ok(object.into())
        } else {
            Err(crate::QdrantError::JsonToPayload(value))
        }
    }
}

#[cfg(feature = "serde")]
impl From<serde_json::Map<String, serde_json::Value>> for Payload {
    /// Convert JSON object into payload
    ///
    /// If you have a JSON object as generic value of type [`Value`](serde_json::Value), you can
    /// convert it with [`Payload::try_from`].
    #[inline]
    fn from(object: serde_json::Map<String, serde_json::Value>) -> Self {
        Payload::from(
            object
                .into_iter()
                .map(|(k, v)| (k, v.into()))
                .collect::<HashMap<String, Value>>(),
        )
    }
}

#[cfg(feature = "serde")]
impl From<HashMap<String, serde_json::Value>> for Payload {
    fn from(value: HashMap<String, serde_json::Value>) -> Self {
        Payload::from(
            value
                .into_iter()
                .map(|(k, v)| (k, v.into()))
                .collect::<HashMap<String, Value>>(),
        )
    }
}

impl<K, const N: usize> From<[(K, Value); N]> for Payload
where
    K: Into<String>,
{
    fn from(values: [(K, Value); N]) -> Self {
        let mut map = HashMap::with_capacity(N);
        for (k, v) in values {
            map.insert(k.into(), v);
        }
        Self(map)
    }
}

impl From<GeoPoint> for Value {
    fn from(point: GeoPoint) -> Self {
        use crate::qdrant::value::Kind;

        let map = HashMap::from([
            ("lat".to_string(), point.lat.into()),
            ("lon".to_string(), point.lon.into()),
        ]);

        Self {
            kind: Some(Kind::StructValue(Struct { fields: map })),
        }
    }
}

#[cfg(feature = "serde")]
#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Payload, *};

    #[test]
    fn json_payload_round_trip() {
        let payload: Payload = vec![
            ("some_string", "Bar".into()),
            ("some_bool", true.into()),
            ("some_int", 12.into()),
            ("some_float", 2.3.into()),
            ("some_seq", vec!["elem1", "elem2"].into()),
            ("some_obj", vec![("key", "value")].into()),
        ]
        .into_iter()
        .collect::<HashMap<_, Value>>()
        .into();

        // payload -> Json string
        let json_value = serde_json::to_string(&payload).unwrap();

        // Json string -> payload
        let payload_back: Payload = serde_json::from_str(&json_value).unwrap();

        // assert round trip
        assert_eq!(payload, payload_back);
    }

    #[test]
    fn payload_from_string() {
        let json = r#"{
            "some_string": "Bar",
            "some_bool": true,
            "some_int": 12,
            "some_float": 2.3,
            "some_seq": ["elem1", "elem2"],
            "some_obj": {"key": "value"}
            }"#;

        // String -> payload
        let parsed_payload: Payload = serde_json::from_str(json).unwrap();

        let expected: Payload = vec![
            ("some_string", "Bar".into()),
            ("some_bool", true.into()),
            ("some_int", 12.into()),
            ("some_float", 2.3.into()),
            ("some_seq", vec!["elem1", "elem2"].into()),
            ("some_obj", vec![("key", "value")].into()),
        ]
        .into_iter()
        .collect::<HashMap<_, Value>>()
        .into();

        // assert expected
        assert_eq!(parsed_payload, expected);
    }

    #[test]
    fn test_json_macro() {
        let json_value = json!({
            "some_string": "Bar",
            "some_bool": true,
            "some_int": 12,
            "some_float": 2.3,
            "some_seq": ["elem1", "elem2"],
            "some_obj": {"key": "value"}
        });

        let payload: Payload = Payload::try_from(json_value).unwrap();

        eprintln!("payload = {payload:#?}");
    }

    #[test]
    fn deserialize_newtype_struct() {
        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        struct Inner {
            city: String,
            count: u32,
        }

        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        struct Wrapper(Inner);

        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        struct Outer(Wrapper);

        #[derive(Deserialize, Serialize, Debug, PartialEq)]
        struct MapWrapper(HashMap<String, String>);

        #[derive(Deserialize, Debug, PartialEq)]
        struct IntWrapper(u32);

        let expected = Wrapper(Inner {
            city: "Berlin".to_string(),
            count: 42,
        });
        let json_value = serde_json::to_value(&expected).unwrap();
        let payload = Payload::try_from(json_value.clone()).unwrap();
        assert_eq!(
            serde_json::from_value::<Wrapper>(json_value).unwrap(),
            expected
        );
        assert_eq!(payload.deserialize::<Wrapper>().unwrap(), expected);

        let nested = Outer(expected);
        let payload = Payload::try_from(serde_json::to_value(&nested).unwrap()).unwrap();
        assert_eq!(payload.deserialize::<Outer>().unwrap(), nested);

        let map_wrapper = MapWrapper(HashMap::from([("city".to_string(), "Berlin".to_string())]));
        let payload = Payload::try_from(serde_json::to_value(&map_wrapper).unwrap()).unwrap();
        assert_eq!(payload.deserialize::<MapWrapper>().unwrap(), map_wrapper);

        let obj_json = json!({"city": "Berlin"});
        let payload = Payload::try_from(obj_json.clone()).unwrap();
        assert!(serde_json::from_value::<IntWrapper>(obj_json).is_err());
        assert!(matches!(
            payload.deserialize::<IntWrapper>(),
            Err(QdrantError::PayloadDeserialization(_))
        ));
    }

    #[test]
    fn deserialize_top_level_option() {
        #[derive(Deserialize, Debug, PartialEq)]
        struct Inner {
            city: String,
            count: u32,
        }

        #[derive(Deserialize, Debug, PartialEq)]
        struct Wrapper(Inner);

        #[derive(Deserialize, Debug, PartialEq)]
        struct OptWrapper(Option<Inner>);

        let payload = Payload::try_from(json!({"city": "Berlin", "count": 42})).unwrap();
        assert_eq!(
            payload.clone().deserialize::<Option<Inner>>().unwrap(),
            Some(Inner {
                city: "Berlin".to_string(),
                count: 42,
            })
        );
        assert_eq!(
            payload.clone().deserialize::<Option<Wrapper>>().unwrap(),
            Some(Wrapper(Inner {
                city: "Berlin".to_string(),
                count: 42,
            }))
        );
        assert_eq!(
            payload.deserialize::<OptWrapper>().unwrap(),
            OptWrapper(Some(Inner {
                city: "Berlin".to_string(),
                count: 42,
            }))
        );

        assert_eq!(
            serde_json::from_value::<Option<HashMap<String, String>>>(json!({})).unwrap(),
            Some(HashMap::new())
        );
        assert_eq!(
            Payload::new()
                .deserialize::<Option<HashMap<String, String>>>()
                .unwrap(),
            Some(HashMap::new())
        );

        assert!(serde_json::from_value::<Option<Inner>>(json!({})).is_err());
        assert!(matches!(
            Payload::new().deserialize::<Option<Inner>>(),
            Err(QdrantError::PayloadDeserialization(_))
        ));
    }

    #[test]
    fn deserialize_rejects_sequence_target() {
        let json_value = json!({"a": 1, "b": 2});
        let payload = Payload::try_from(json_value.clone()).unwrap();

        assert!(serde_json::from_value::<Vec<(String, i32)>>(json_value).is_err());
        assert!(matches!(
            payload.deserialize::<Vec<(String, i32)>>(),
            Err(QdrantError::PayloadDeserialization(_))
        ));
    }
}
