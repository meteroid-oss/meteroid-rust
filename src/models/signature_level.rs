// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a signer proves who they are: `simple` by the link sent to them; `verified` also by a
/// code sent to their email or phone.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SignatureLevel {
    Simple,
    Verified,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SignatureLevel {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Simple => "simple",
            Self::Verified => "verified",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SignatureLevel {
    fn from(value: &str) -> Self {
        match value {
            "simple" => Self::Simple,
            "verified" => Self::Verified,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SignatureLevel {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SignatureLevel {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SignatureLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SignatureLevel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SignatureLevel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SignatureLevel {
    fn encode(&self) -> String {
        self.to_string()
    }
}
