// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a negotiated price moves: `keep_discount` (the target's price less the discount held),
/// `keep` (the same amount), `list` (the target's price).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutNegotiatedPrices {
    KeepDiscount,
    Keep,
    List,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutNegotiatedPrices {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::KeepDiscount => "keep_discount",
            Self::Keep => "keep",
            Self::List => "list",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutNegotiatedPrices {
    fn from(value: &str) -> Self {
        match value {
            "keep_discount" => Self::KeepDiscount,
            "keep" => Self::Keep,
            "list" => Self::List,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutNegotiatedPrices {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutNegotiatedPrices {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutNegotiatedPrices {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutNegotiatedPrices {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutNegotiatedPrices {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutNegotiatedPrices {
    fn encode(&self) -> String {
        self.to_string()
    }
}
