// this file is @generated

/// A property's value: a string, a number or a boolean. Metering keeps every value as text: a
/// number as written (`1048576`, `0.25`; send a string to keep a value past 2^64 or 17
/// significant digits exact), a boolean as `true` or `false`. `null`, an object or an array is
/// refused.
///
/// One of string, number or boolean.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum EventPropertyValue {
    String(String),
    Number(f64),
    Boolean(bool),
    /// A value of another JSON type, as received.
    Unknown(serde_json::Value),
}

impl EventPropertyValue {
    /// The value, if it is a string.
    #[must_use]
    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value.as_str()),
            _ => None,
        }
    }

    /// The value, if it is a number.
    #[must_use]
    pub fn as_number(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    /// The value, if it is a boolean.
    #[must_use]
    pub fn as_boolean(&self) -> Option<bool> {
        match self {
            Self::Boolean(value) => Some(*value),
            _ => None,
        }
    }
}

impl From<String> for EventPropertyValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for EventPropertyValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<f64> for EventPropertyValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<bool> for EventPropertyValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl serde::Serialize for EventPropertyValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::String(value) => serde::Serialize::serialize(value, serializer),
            Self::Number(value) => serde::Serialize::serialize(value, serializer),
            Self::Boolean(value) => serde::Serialize::serialize(value, serializer),
            Self::Unknown(value) => serde::Serialize::serialize(value, serializer),
        }
    }
}

impl<'de> serde::Deserialize<'de> for EventPropertyValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Ok(match crate::models::codec::json_type(&value) {
            "string" | "empty" => Self::String(crate::models::codec::from_value(value)?),
            "integer" | "number" => Self::Number(crate::models::codec::from_value(value)?),
            "boolean" => Self::Boolean(crate::models::codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
