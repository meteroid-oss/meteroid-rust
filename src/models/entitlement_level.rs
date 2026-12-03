// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// `FEATURE` follows the feature's level, `CUSTOMER` is across all the customer's resources,
/// `TYPE` is per resource of `level_type_id`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum EntitlementLevel {
    Feature,
    Customer,
    Type,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl EntitlementLevel {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Feature => "FEATURE",
            Self::Customer => "CUSTOMER",
            Self::Type => "TYPE",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for EntitlementLevel {
    fn from(value: &str) -> Self {
        match value {
            "FEATURE" => Self::Feature,
            "CUSTOMER" => Self::Customer,
            "TYPE" => Self::Type,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for EntitlementLevel {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for EntitlementLevel {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for EntitlementLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for EntitlementLevel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EntitlementLevel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for EntitlementLevel {
    fn encode(&self) -> String {
        self.to_string()
    }
}
