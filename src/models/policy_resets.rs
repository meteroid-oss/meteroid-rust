// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PolicyResets {
    BillingCycle,
    Calendar,
    Fixed,
    Sliding,
    Never,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PolicyResets {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::BillingCycle => "BILLING_CYCLE",
            Self::Calendar => "CALENDAR",
            Self::Fixed => "FIXED",
            Self::Sliding => "SLIDING",
            Self::Never => "NEVER",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PolicyResets {
    fn from(value: &str) -> Self {
        match value {
            "BILLING_CYCLE" => Self::BillingCycle,
            "CALENDAR" => Self::Calendar,
            "FIXED" => Self::Fixed,
            "SLIDING" => Self::Sliding,
            "NEVER" => Self::Never,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PolicyResets {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PolicyResets {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PolicyResets {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PolicyResets {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PolicyResets {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PolicyResets {
    fn encode(&self) -> String {
        self.to_string()
    }
}
