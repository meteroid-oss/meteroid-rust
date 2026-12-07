// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A sales-led subscription's review by its owner: `pending`, `accepted`, `adjusted` (its prices
/// or date), `kept` where it is; `none` when it needs none.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutReview {
    None,
    Pending,
    Accepted,
    Adjusted,
    Kept,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutReview {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Pending => "pending",
            Self::Accepted => "accepted",
            Self::Adjusted => "adjusted",
            Self::Kept => "kept",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutReview {
    fn from(value: &str) -> Self {
        match value {
            "none" => Self::None,
            "pending" => Self::Pending,
            "accepted" => Self::Accepted,
            "adjusted" => Self::Adjusted,
            "kept" => Self::Kept,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutReview {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutReview {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutReview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutReview {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutReview {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutReview {
    fn encode(&self) -> String {
        self.to_string()
    }
}
