// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What an owner's silence decides at the review deadline: `keep` where it is, or `accept`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutReviewDefault {
    Keep,
    Accept,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutReviewDefault {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Keep => "keep",
            Self::Accept => "accept",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutReviewDefault {
    fn from(value: &str) -> Self {
        match value {
            "keep" => Self::Keep,
            "accept" => Self::Accept,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutReviewDefault {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutReviewDefault {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutReviewDefault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutReviewDefault {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutReviewDefault {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutReviewDefault {
    fn encode(&self) -> String {
        self.to_string()
    }
}
