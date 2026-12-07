// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a payment is: `ready`, to be sent to the provider; `pending`, waiting for the provider;
/// `settled`; `cancelled`; `failed`; `refunded`, settled then wholly clawed back (a refund, a
/// chargeback, a lost dispute).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PaymentState {
    Ready,
    Pending,
    Settled,
    Cancelled,
    Failed,
    Refunded,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl PaymentState {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ready => "ready",
            Self::Pending => "pending",
            Self::Settled => "settled",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
            Self::Refunded => "refunded",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for PaymentState {
    fn from(value: &str) -> Self {
        match value {
            "ready" => Self::Ready,
            "pending" => Self::Pending,
            "settled" => Self::Settled,
            "cancelled" => Self::Cancelled,
            "failed" => Self::Failed,
            "refunded" => Self::Refunded,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for PaymentState {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for PaymentState {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for PaymentState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for PaymentState {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for PaymentState {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for PaymentState {
    fn encode(&self) -> String {
        self.to_string()
    }
}
