// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a quote's charge comes from: `plan` its plan's (its price the plan's, overridden or
/// discounted); `add_on` an add-on's; `added` added to this quote beside its plan.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum QuoteChargeOrigin {
    Plan,
    AddOn,
    Added,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl QuoteChargeOrigin {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Plan => "plan",
            Self::AddOn => "add_on",
            Self::Added => "added",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for QuoteChargeOrigin {
    fn from(value: &str) -> Self {
        match value {
            "plan" => Self::Plan,
            "add_on" => Self::AddOn,
            "added" => Self::Added,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for QuoteChargeOrigin {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for QuoteChargeOrigin {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for QuoteChargeOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for QuoteChargeOrigin {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for QuoteChargeOrigin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for QuoteChargeOrigin {
    fn encode(&self) -> String {
        self.to_string()
    }
}
