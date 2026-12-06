// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a grant's credit lapsed.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum GrantLapseReason {
    Expired,
    SubscriptionEnded,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl GrantLapseReason {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Expired => "expired",
            Self::SubscriptionEnded => "subscription_ended",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for GrantLapseReason {
    fn from(value: &str) -> Self {
        match value {
            "expired" => Self::Expired,
            "subscription_ended" => Self::SubscriptionEnded,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for GrantLapseReason {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for GrantLapseReason {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for GrantLapseReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for GrantLapseReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for GrantLapseReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for GrantLapseReason {
    fn encode(&self) -> String {
        self.to_string()
    }
}
