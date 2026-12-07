// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a card's rates are in: `money`, a rate per currency on each key; `credit_unit`, rates in
/// the card's one credit unit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Denomination {
    Money,
    CreditUnit,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Denomination {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Money => "money",
            Self::CreditUnit => "credit_unit",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Denomination {
    fn from(value: &str) -> Self {
        match value {
            "money" => Self::Money,
            "credit_unit" => Self::CreditUnit,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Denomination {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Denomination {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Denomination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Denomination {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Denomination {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Denomination {
    fn encode(&self) -> String {
        self.to_string()
    }
}
