// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a row combines with the value of the owners before it: the feature's defaults, then the
/// plan and its version, the subscription, its add-ons and the customer's overrides, in that
/// order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum EntitlementEffect {
    Set,
    Add,
    RaiseTo,
    CapAt,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl EntitlementEffect {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Set => "set",
            Self::Add => "add",
            Self::RaiseTo => "raise_to",
            Self::CapAt => "cap_at",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for EntitlementEffect {
    fn from(value: &str) -> Self {
        match value {
            "set" => Self::Set,
            "add" => Self::Add,
            "raise_to" => Self::RaiseTo,
            "cap_at" => Self::CapAt,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for EntitlementEffect {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for EntitlementEffect {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for EntitlementEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for EntitlementEffect {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EntitlementEffect {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for EntitlementEffect {
    fn encode(&self) -> String {
        self.to_string()
    }
}
