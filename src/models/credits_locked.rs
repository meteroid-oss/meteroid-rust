// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why the dashboard does not edit a grant's credits from the grant: they are edited on the
/// credit charges.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CreditsLocked {
    Published,
    SeveralCharges,
    Varies,
    AddOn,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CreditsLocked {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Published => "published",
            Self::SeveralCharges => "several_charges",
            Self::Varies => "varies",
            Self::AddOn => "add_on",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CreditsLocked {
    fn from(value: &str) -> Self {
        match value {
            "published" => Self::Published,
            "several_charges" => Self::SeveralCharges,
            "varies" => Self::Varies,
            "add_on" => Self::AddOn,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CreditsLocked {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CreditsLocked {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CreditsLocked {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CreditsLocked {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CreditsLocked {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CreditsLocked {
    fn encode(&self) -> String {
        self.to_string()
    }
}
