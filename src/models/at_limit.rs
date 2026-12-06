// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What reaching a limit does. `deny`: a check past the limit plus `grace_percent` answers refused,
/// advice your app enforces: usage it still sends is ingested and billed. `allow_and_bill`: never
/// refused, and bills nothing itself: only a price on the metric does, from its own included units.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AtLimit {
    Deny,
    AllowAndBill,
    DenyNew,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl AtLimit {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Deny => "deny",
            Self::AllowAndBill => "allow_and_bill",
            Self::DenyNew => "deny_new",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for AtLimit {
    fn from(value: &str) -> Self {
        match value {
            "deny" => Self::Deny,
            "allow_and_bill" => Self::AllowAndBill,
            "deny_new" => Self::DenyNew,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for AtLimit {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for AtLimit {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for AtLimit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for AtLimit {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AtLimit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for AtLimit {
    fn encode(&self) -> String {
        self.to_string()
    }
}
