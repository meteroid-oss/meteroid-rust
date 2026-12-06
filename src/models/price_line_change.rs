// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a rollout does to one of a subscription's prices.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PriceLineChange {
    Repriced,
    Kept,
    Added,
    Removed,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PriceLineChange {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Repriced => "repriced",
            Self::Kept => "kept",
            Self::Added => "added",
            Self::Removed => "removed",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PriceLineChange {
    fn from(value: &str) -> Self {
        match value {
            "repriced" => Self::Repriced,
            "kept" => Self::Kept,
            "added" => Self::Added,
            "removed" => Self::Removed,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PriceLineChange {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PriceLineChange {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PriceLineChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PriceLineChange {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PriceLineChange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PriceLineChange {
    fn encode(&self) -> String {
        self.to_string()
    }
}
