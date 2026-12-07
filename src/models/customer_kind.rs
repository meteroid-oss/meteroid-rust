// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A company, or a person (B2C): a person is named by `first_name` and `last_name`, and needs a
/// billing country. `company`: a business, named by `name` (the default); `individual`: a person,
/// whose `name` is made of `first_name` and `last_name`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CustomerKind {
    Company,
    Individual,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CustomerKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Company => "company",
            Self::Individual => "individual",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CustomerKind {
    fn from(value: &str) -> Self {
        match value {
            "company" => Self::Company,
            "individual" => Self::Individual,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CustomerKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CustomerKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CustomerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CustomerKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CustomerKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CustomerKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
