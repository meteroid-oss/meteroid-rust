// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How the customer was acquired.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AcquisitionMotion {
    SelfServe,
    Sales,
    Partner,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl AcquisitionMotion {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::SelfServe => "self_serve",
            Self::Sales => "sales",
            Self::Partner => "partner",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for AcquisitionMotion {
    fn from(value: &str) -> Self {
        match value {
            "self_serve" => Self::SelfServe,
            "sales" => Self::Sales,
            "partner" => Self::Partner,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for AcquisitionMotion {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for AcquisitionMotion {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for AcquisitionMotion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for AcquisitionMotion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AcquisitionMotion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for AcquisitionMotion {
    fn encode(&self) -> String {
        self.to_string()
    }
}
