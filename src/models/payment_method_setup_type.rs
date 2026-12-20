// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a customer sets up: a card, or a direct debit mandate on their bank account.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PaymentMethodSetupType {
    Card,
    DirectDebit,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PaymentMethodSetupType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Card => "card",
            Self::DirectDebit => "direct_debit",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PaymentMethodSetupType {
    fn from(value: &str) -> Self {
        match value {
            "card" => Self::Card,
            "direct_debit" => Self::DirectDebit,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PaymentMethodSetupType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PaymentMethodSetupType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PaymentMethodSetupType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PaymentMethodSetupType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PaymentMethodSetupType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PaymentMethodSetupType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
