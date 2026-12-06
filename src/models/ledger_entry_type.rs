// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What moved the credit. `invoice_return` is given back by a voided invoice or a credit note;
/// `credit_reversal` is removed by a credit note, by hand or by a reversed payment;
/// `credit_reinstatement` is restored once a reversed payment is recovered.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LedgerEntryType {
    Credit,
    InvoiceApplication,
    InvoiceReturn,
    CreditReversal,
    CreditReinstatement,
    CreditExpiry,
    CreditRollover,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl LedgerEntryType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Credit => "credit",
            Self::InvoiceApplication => "invoice_application",
            Self::InvoiceReturn => "invoice_return",
            Self::CreditReversal => "credit_reversal",
            Self::CreditReinstatement => "credit_reinstatement",
            Self::CreditExpiry => "credit_expiry",
            Self::CreditRollover => "credit_rollover",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for LedgerEntryType {
    fn from(value: &str) -> Self {
        match value {
            "credit" => Self::Credit,
            "invoice_application" => Self::InvoiceApplication,
            "invoice_return" => Self::InvoiceReturn,
            "credit_reversal" => Self::CreditReversal,
            "credit_reinstatement" => Self::CreditReinstatement,
            "credit_expiry" => Self::CreditExpiry,
            "credit_rollover" => Self::CreditRollover,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for LedgerEntryType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for LedgerEntryType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for LedgerEntryType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for LedgerEntryType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for LedgerEntryType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for LedgerEntryType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
