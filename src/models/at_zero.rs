// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What usage priced in a credit unit does once the customer's credit in it runs out, in the
/// words of a feature's `at_limit`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AtZero {
    DenyNew,
    AllowAndBill,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl AtZero {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::DenyNew => "deny_new",
            Self::AllowAndBill => "allow_and_bill",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for AtZero {
    fn from(value: &str) -> Self {
        match value {
            "deny_new" => Self::DenyNew,
            "allow_and_bill" => Self::AllowAndBill,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for AtZero {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for AtZero {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for AtZero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for AtZero {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AtZero {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for AtZero {
    fn encode(&self) -> String {
        self.to_string()
    }
}
