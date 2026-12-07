// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A value feature's type: a `number`, a `text`, one of a `select`'s options, or `json`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FeatureValueType {
    Number,
    Text,
    Select,
    Json,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl FeatureValueType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Number => "number",
            Self::Text => "text",
            Self::Select => "select",
            Self::Json => "json",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for FeatureValueType {
    fn from(value: &str) -> Self {
        match value {
            "number" => Self::Number,
            "text" => Self::Text,
            "select" => Self::Select,
            "json" => Self::Json,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for FeatureValueType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for FeatureValueType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for FeatureValueType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for FeatureValueType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for FeatureValueType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for FeatureValueType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
