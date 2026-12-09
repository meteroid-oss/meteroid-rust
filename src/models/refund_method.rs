// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a refund note's money goes back: `payment_method`, refunded by the payment provider on the
/// payment it was collected by; `external`, given back outside Meteroid (a transfer), recorded
/// as done.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RefundMethod {
    PaymentMethod,
    External,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RefundMethod {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::PaymentMethod => "payment_method",
            Self::External => "external",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RefundMethod {
    fn from(value: &str) -> Self {
        match value {
            "payment_method" => Self::PaymentMethod,
            "external" => Self::External,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RefundMethod {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RefundMethod {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RefundMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RefundMethod {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RefundMethod {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RefundMethod {
    fn encode(&self) -> String {
        self.to_string()
    }
}
