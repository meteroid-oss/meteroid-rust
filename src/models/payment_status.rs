// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What is paid of an invoice: `unpaid`, `partially_paid`, `paid`; `errored`, its last payment
/// failed; `processing`, a payment is accepted by the provider, not settled yet (direct debit);
/// `carried`, below the minimum charge, owed on the customer's next invoice and paid with it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PaymentStatus {
    Unpaid,
    PartiallyPaid,
    Paid,
    Errored,
    Processing,
    Carried,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PaymentStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Unpaid => "unpaid",
            Self::PartiallyPaid => "partially_paid",
            Self::Paid => "paid",
            Self::Errored => "errored",
            Self::Processing => "processing",
            Self::Carried => "carried",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PaymentStatus {
    fn from(value: &str) -> Self {
        match value {
            "unpaid" => Self::Unpaid,
            "partially_paid" => Self::PartiallyPaid,
            "paid" => Self::Paid,
            "errored" => Self::Errored,
            "processing" => Self::Processing,
            "carried" => Self::Carried,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PaymentStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PaymentStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PaymentStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PaymentStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PaymentStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PaymentStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
