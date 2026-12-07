// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a tiered price reads its tiers: `graduated`, each unit at the price of the tier it falls
/// in; `volume`, every unit at the price of the tier the whole quantity falls in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TierMode {
    Graduated,
    Volume,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TierMode {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Graduated => "graduated",
            Self::Volume => "volume",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TierMode {
    fn from(value: &str) -> Self {
        match value {
            "graduated" => Self::Graduated,
            "volume" => Self::Volume,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TierMode {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TierMode {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TierMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TierMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TierMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TierMode {
    fn encode(&self) -> String {
        self.to_string()
    }
}
