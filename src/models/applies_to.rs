// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What the credit pays: `all`, any charge (the default), or `usage` charges only.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AppliesTo {
    All,
    Usage,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl AppliesTo {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::All => "all",
            Self::Usage => "usage",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for AppliesTo {
    fn from(value: &str) -> Self {
        match value {
            "all" => Self::All,
            "usage" => Self::Usage,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for AppliesTo {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for AppliesTo {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for AppliesTo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for AppliesTo {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AppliesTo {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for AppliesTo {
    fn encode(&self) -> String {
        self.to_string()
    }
}
