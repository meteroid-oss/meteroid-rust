// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why an answer may not be the one meant, for a person to act on.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CheckHint {
    ResourceOmitted,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CheckHint {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResourceOmitted => "resource_omitted",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CheckHint {
    fn from(value: &str) -> Self {
        match value {
            "resource_omitted" => Self::ResourceOmitted,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CheckHint {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CheckHint {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CheckHint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CheckHint {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CheckHint {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CheckHint {
    fn encode(&self) -> String {
        self.to_string()
    }
}
