// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Whom an offer is given once: once per `offer`, per `plan`, per `product_family` (a customer's
/// subscriptions to any plan of the family), or `unlimited`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OfferOncePer {
    Offer,
    Plan,
    ProductFamily,
    Unlimited,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OfferOncePer {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Offer => "offer",
            Self::Plan => "plan",
            Self::ProductFamily => "product_family",
            Self::Unlimited => "unlimited",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OfferOncePer {
    fn from(value: &str) -> Self {
        match value {
            "offer" => Self::Offer,
            "plan" => Self::Plan,
            "product_family" => Self::ProductFamily,
            "unlimited" => Self::Unlimited,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OfferOncePer {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OfferOncePer {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OfferOncePer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OfferOncePer {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OfferOncePer {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OfferOncePer {
    fn encode(&self) -> String {
        self.to_string()
    }
}
