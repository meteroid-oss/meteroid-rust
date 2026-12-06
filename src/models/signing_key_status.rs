// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A signing key's state: `active`, it signs new licenses; `retired`, rotated out and still
/// published in the JWKS so the licenses it signed keep verifying.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SigningKeyStatus {
    Active,
    Retired,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SigningKeyStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Retired => "retired",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SigningKeyStatus {
    fn from(value: &str) -> Self {
        match value {
            "active" => Self::Active,
            "retired" => Self::Retired,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SigningKeyStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SigningKeyStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SigningKeyStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SigningKeyStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SigningKeyStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SigningKeyStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
