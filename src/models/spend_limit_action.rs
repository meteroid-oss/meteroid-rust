// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What the limit's owner wants once it is reached. Meteroid only alerts and reports it: your
/// product stops usage, or not.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SpendLimitAction {
    Notify,
    Stop,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SpendLimitAction {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Notify => "notify",
            Self::Stop => "stop",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SpendLimitAction {
    fn from(value: &str) -> Self {
        match value {
            "notify" => Self::Notify,
            "stop" => Self::Stop,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SpendLimitAction {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SpendLimitAction {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SpendLimitAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SpendLimitAction {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SpendLimitAction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SpendLimitAction {
    fn encode(&self) -> String {
        self.to_string()
    }
}
