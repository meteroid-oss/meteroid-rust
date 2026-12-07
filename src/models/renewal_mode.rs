// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What the date of a renewal notice is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RenewalMode {
    Renewing,
    Ending,
    Cancelling,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RenewalMode {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Renewing => "renewing",
            Self::Ending => "ending",
            Self::Cancelling => "cancelling",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RenewalMode {
    fn from(value: &str) -> Self {
        match value {
            "renewing" => Self::Renewing,
            "ending" => Self::Ending,
            "cancelling" => Self::Cancelling,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RenewalMode {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RenewalMode {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RenewalMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RenewalMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RenewalMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RenewalMode {
    fn encode(&self) -> String {
        self.to_string()
    }
}
