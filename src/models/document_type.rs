// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a document a change issues is: `invoice` the prorated charges, issued when the change
/// applies; `credit_note` the unused time given back, issued when it applies, its amounts
/// negative; `next_invoice` the next renewal, under the change.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DocumentType {
    Invoice,
    CreditNote,
    NextInvoice,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl DocumentType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Invoice => "invoice",
            Self::CreditNote => "credit_note",
            Self::NextInvoice => "next_invoice",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for DocumentType {
    fn from(value: &str) -> Self {
        match value {
            "invoice" => Self::Invoice,
            "credit_note" => Self::CreditNote,
            "next_invoice" => Self::NextInvoice,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for DocumentType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for DocumentType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for DocumentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for DocumentType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for DocumentType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for DocumentType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
