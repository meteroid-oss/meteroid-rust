// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a grant's window counts from: `start` the subscription's start, its trial's first day
/// when it has one; `billing_start` when billing starts, a free trial's end.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OfferGrantFrom {
    Start,
    BillingStart,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OfferGrantFrom {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Start => "start",
            Self::BillingStart => "billing_start",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OfferGrantFrom {
    fn from(value: &str) -> Self {
        match value {
            "start" => Self::Start,
            "billing_start" => Self::BillingStart,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OfferGrantFrom {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OfferGrantFrom {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OfferGrantFrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OfferGrantFrom {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OfferGrantFrom {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OfferGrantFrom {
    fn encode(&self) -> String {
        self.to_string()
    }
}
