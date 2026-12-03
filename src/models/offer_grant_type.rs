// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a grant gives.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OfferGrantType {
    Discount,
    Credit,
    Entitlement,
    AddOn,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OfferGrantType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Discount => "DISCOUNT",
            Self::Credit => "CREDIT",
            Self::Entitlement => "ENTITLEMENT",
            Self::AddOn => "ADD_ON",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OfferGrantType {
    fn from(value: &str) -> Self {
        match value {
            "DISCOUNT" => Self::Discount,
            "CREDIT" => Self::Credit,
            "ENTITLEMENT" => Self::Entitlement,
            "ADD_ON" => Self::AddOn,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OfferGrantType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OfferGrantType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OfferGrantType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OfferGrantType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OfferGrantType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OfferGrantType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
