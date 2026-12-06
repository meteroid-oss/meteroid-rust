// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The status a credit note is issued in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum IssuedStatus {
    Finalized,
    Draft,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl IssuedStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Finalized => "finalized",
            Self::Draft => "draft",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for IssuedStatus {
    fn from(value: &str) -> Self {
        match value {
            "finalized" => Self::Finalized,
            "draft" => Self::Draft,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for IssuedStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for IssuedStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for IssuedStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for IssuedStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for IssuedStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for IssuedStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
