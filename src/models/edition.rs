// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The software serving the API.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Edition {
    Oss,
    Enterprise,
    Cloud,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Edition {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Oss => "oss",
            Self::Enterprise => "enterprise",
            Self::Cloud => "cloud",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Edition {
    fn from(value: &str) -> Self {
        match value {
            "oss" => Self::Oss,
            "enterprise" => Self::Enterprise,
            "cloud" => Self::Cloud,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Edition {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Edition {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Edition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Edition {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Edition {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Edition {
    fn encode(&self) -> String {
        self.to_string()
    }
}
