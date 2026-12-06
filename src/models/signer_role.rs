// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A signature given: `customer` by a recipient, `countersigner` by the seller.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SignerRole {
    Customer,
    Countersigner,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SignerRole {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Customer => "customer",
            Self::Countersigner => "countersigner",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SignerRole {
    fn from(value: &str) -> Self {
        match value {
            "customer" => Self::Customer,
            "countersigner" => Self::Countersigner,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SignerRole {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SignerRole {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SignerRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SignerRole {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SignerRole {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SignerRole {
    fn encode(&self) -> String {
        self.to_string()
    }
}
