// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where the spend stands against the limit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SpendLimitStatus {
    Measuring,
    Ok,
    Warning,
    Reached,
    Inactive,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SpendLimitStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Measuring => "measuring",
            Self::Ok => "ok",
            Self::Warning => "warning",
            Self::Reached => "reached",
            Self::Inactive => "inactive",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SpendLimitStatus {
    fn from(value: &str) -> Self {
        match value {
            "measuring" => Self::Measuring,
            "ok" => Self::Ok,
            "warning" => Self::Warning,
            "reached" => Self::Reached,
            "inactive" => Self::Inactive,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SpendLimitStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SpendLimitStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SpendLimitStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SpendLimitStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SpendLimitStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SpendLimitStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
