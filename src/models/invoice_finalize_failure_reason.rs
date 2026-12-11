// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a draft could not be issued.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum InvoiceFinalizeFailureReason {
    Usage,
    Tax,
    Credit,
    Unrated,
    Other,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl InvoiceFinalizeFailureReason {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Usage => "usage",
            Self::Tax => "tax",
            Self::Credit => "credit",
            Self::Unrated => "unrated",
            Self::Other => "other",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for InvoiceFinalizeFailureReason {
    fn from(value: &str) -> Self {
        match value {
            "usage" => Self::Usage,
            "tax" => Self::Tax,
            "credit" => Self::Credit,
            "unrated" => Self::Unrated,
            "other" => Self::Other,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for InvoiceFinalizeFailureReason {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for InvoiceFinalizeFailureReason {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for InvoiceFinalizeFailureReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for InvoiceFinalizeFailureReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for InvoiceFinalizeFailureReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for InvoiceFinalizeFailureReason {
    fn encode(&self) -> String {
        self.to_string()
    }
}
