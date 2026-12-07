// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a payment was clawed back. `chargeback`, `debtor_recall` (a direct debit recalled) and
/// `dispute` (lost) leave the invoice paid and mark the payment disputed; any other kind makes
/// the amount due again.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ReversalKind {
    Refund,
    Chargeback,
    DebtorRecall,
    InsufficientFunds,
    MandateInvalid,
    Returned,
    Dispute,
    Other,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl ReversalKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Refund => "refund",
            Self::Chargeback => "chargeback",
            Self::DebtorRecall => "debtor_recall",
            Self::InsufficientFunds => "insufficient_funds",
            Self::MandateInvalid => "mandate_invalid",
            Self::Returned => "returned",
            Self::Dispute => "dispute",
            Self::Other => "other",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for ReversalKind {
    fn from(value: &str) -> Self {
        match value {
            "refund" => Self::Refund,
            "chargeback" => Self::Chargeback,
            "debtor_recall" => Self::DebtorRecall,
            "insufficient_funds" => Self::InsufficientFunds,
            "mandate_invalid" => Self::MandateInvalid,
            "returned" => Self::Returned,
            "dispute" => Self::Dispute,
            "other" => Self::Other,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ReversalKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for ReversalKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for ReversalKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ReversalKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ReversalKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for ReversalKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
