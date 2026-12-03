// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How an offer came to a subscription.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OfferApplicationSource {
    Plan,
    Catalog,
    Coupon,
    Retention,
    Quote,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OfferApplicationSource {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Plan => "PLAN",
            Self::Catalog => "CATALOG",
            Self::Coupon => "COUPON",
            Self::Retention => "RETENTION",
            Self::Quote => "QUOTE",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OfferApplicationSource {
    fn from(value: &str) -> Self {
        match value {
            "PLAN" => Self::Plan,
            "CATALOG" => Self::Catalog,
            "COUPON" => Self::Coupon,
            "RETENTION" => Self::Retention,
            "QUOTE" => Self::Quote,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OfferApplicationSource {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OfferApplicationSource {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OfferApplicationSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OfferApplicationSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OfferApplicationSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OfferApplicationSource {
    fn encode(&self) -> String {
        self.to_string()
    }
}
