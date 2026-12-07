// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where the usage came from: `read` when checking, or `live`: kept up to date as usage events
/// arrive (a plan feature). A credit balance read is the balance as invoiced, before the usage
/// not invoiced yet; a live one takes that usage out.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum UsageSource {
    Read,
    Live,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl UsageSource {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Read => "read",
            Self::Live => "live",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for UsageSource {
    fn from(value: &str) -> Self {
        match value {
            "read" => Self::Read,
            "live" => Self::Live,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for UsageSource {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for UsageSource {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for UsageSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for UsageSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for UsageSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for UsageSource {
    fn encode(&self) -> String {
        self.to_string()
    }
}
