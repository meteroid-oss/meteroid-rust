// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// `DENY`: a check past the limit plus `grace_pct` answers refused, advice your app enforces: usage
/// it still sends is ingested and billed. `ALLOW_AND_BILL`: never refused, and bills nothing itself:
/// only a price on the metric does, from its own included units. `DENY_NEW`: limits your app counts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PolicyAtLimit {
    Deny,
    AllowAndBill,
    DenyNew,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PolicyAtLimit {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Deny => "DENY",
            Self::AllowAndBill => "ALLOW_AND_BILL",
            Self::DenyNew => "DENY_NEW",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PolicyAtLimit {
    fn from(value: &str) -> Self {
        match value {
            "DENY" => Self::Deny,
            "ALLOW_AND_BILL" => Self::AllowAndBill,
            "DENY_NEW" => Self::DenyNew,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PolicyAtLimit {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PolicyAtLimit {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PolicyAtLimit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PolicyAtLimit {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PolicyAtLimit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PolicyAtLimit {
    fn encode(&self) -> String {
        self.to_string()
    }
}
