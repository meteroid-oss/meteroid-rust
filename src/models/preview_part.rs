// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A part of a preview that could not be priced, left out of it: `invoice` the invoice the change
/// issues; `credit_note` the credit note it issues; `next_invoice` the renewal under it;
/// `subscription_after` the subscription it leaves, which then reads the new charges on the
/// subscription as it stands, its MRR possibly left out.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PreviewPart {
    Invoice,
    CreditNote,
    NextInvoice,
    SubscriptionAfter,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PreviewPart {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Invoice => "invoice",
            Self::CreditNote => "credit_note",
            Self::NextInvoice => "next_invoice",
            Self::SubscriptionAfter => "subscription_after",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PreviewPart {
    fn from(value: &str) -> Self {
        match value {
            "invoice" => Self::Invoice,
            "credit_note" => Self::CreditNote,
            "next_invoice" => Self::NextInvoice,
            "subscription_after" => Self::SubscriptionAfter,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PreviewPart {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PreviewPart {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PreviewPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PreviewPart {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PreviewPart {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PreviewPart {
    fn encode(&self) -> String {
        self.to_string()
    }
}
