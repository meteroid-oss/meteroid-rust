// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How an offer came to the subscription: `plan` its plan's start offer; `catalog` a catalog
/// offer named for it; `coupon` a coupon's code; `retention` the cancel flow; `quote` the quote
/// it was converted from.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OfferGrantSourceType {
    Plan,
    Catalog,
    Coupon,
    Retention,
    Quote,
    Phase,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OfferGrantSourceType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Plan => "plan",
            Self::Catalog => "catalog",
            Self::Coupon => "coupon",
            Self::Retention => "retention",
            Self::Quote => "quote",
            Self::Phase => "phase",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OfferGrantSourceType {
    fn from(value: &str) -> Self {
        match value {
            "plan" => Self::Plan,
            "catalog" => Self::Catalog,
            "coupon" => Self::Coupon,
            "retention" => Self::Retention,
            "quote" => Self::Quote,
            "phase" => Self::Phase,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OfferGrantSourceType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OfferGrantSourceType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OfferGrantSourceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OfferGrantSourceType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OfferGrantSourceType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OfferGrantSourceType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
