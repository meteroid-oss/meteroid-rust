// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Who decides for a sales-led subscription: `owner_review` (its account owner) or `automatic`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutSalesLed {
    OwnerReview,
    Automatic,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutSalesLed {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::OwnerReview => "owner_review",
            Self::Automatic => "automatic",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutSalesLed {
    fn from(value: &str) -> Self {
        match value {
            "owner_review" => Self::OwnerReview,
            "automatic" => Self::Automatic,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutSalesLed {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutSalesLed {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutSalesLed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutSalesLed {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutSalesLed {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutSalesLed {
    fn encode(&self) -> String {
        self.to_string()
    }
}
