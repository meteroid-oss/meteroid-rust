// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How the credited amount goes back to the customer: `credit_to_balance`, to the customer's
/// credit balance, drawn on later invoices; `refund`, refunded in money; `debt_cancellation`,
/// what the invoice still owed, cancelled.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CreditNoteType {
    CreditToBalance,
    Refund,
    DebtCancellation,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CreditNoteType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::CreditToBalance => "credit_to_balance",
            Self::Refund => "refund",
            Self::DebtCancellation => "debt_cancellation",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CreditNoteType {
    fn from(value: &str) -> Self {
        match value {
            "credit_to_balance" => Self::CreditToBalance,
            "refund" => Self::Refund,
            "debt_cancellation" => Self::DebtCancellation,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CreditNoteType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CreditNoteType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CreditNoteType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CreditNoteType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CreditNoteType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CreditNoteType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
