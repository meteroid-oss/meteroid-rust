// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a payment method is.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PaymentMethodType {
    Card,
    Transfer,
    DirectDebitSepa,
    DirectDebitAch,
    DirectDebitBacs,
    Other,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PaymentMethodType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Card => "card",
            Self::Transfer => "transfer",
            Self::DirectDebitSepa => "direct_debit_sepa",
            Self::DirectDebitAch => "direct_debit_ach",
            Self::DirectDebitBacs => "direct_debit_bacs",
            Self::Other => "other",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PaymentMethodType {
    fn from(value: &str) -> Self {
        match value {
            "card" => Self::Card,
            "transfer" => Self::Transfer,
            "direct_debit_sepa" => Self::DirectDebitSepa,
            "direct_debit_ach" => Self::DirectDebitAch,
            "direct_debit_bacs" => Self::DirectDebitBacs,
            "other" => Self::Other,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PaymentMethodType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PaymentMethodType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PaymentMethodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PaymentMethodType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PaymentMethodType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PaymentMethodType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
