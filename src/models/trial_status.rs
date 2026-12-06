// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a subscription's trial stands: `active` running; `converted` billing started;
/// `cancelled` the subscription ended with it; `switched` it moved plan; `awaiting_payment`
/// converted without a payment method, billing waiting for its opening invoice's payment;
/// `awaiting_decision` ended with nothing billed until it is decided.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TrialStatus {
    Active,
    Converted,
    Cancelled,
    Switched,
    AwaitingPayment,
    AwaitingDecision,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TrialStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Active => "active",
            Self::Converted => "converted",
            Self::Cancelled => "cancelled",
            Self::Switched => "switched",
            Self::AwaitingPayment => "awaiting_payment",
            Self::AwaitingDecision => "awaiting_decision",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TrialStatus {
    fn from(value: &str) -> Self {
        match value {
            "active" => Self::Active,
            "converted" => Self::Converted,
            "cancelled" => Self::Cancelled,
            "switched" => Self::Switched,
            "awaiting_payment" => Self::AwaitingPayment,
            "awaiting_decision" => Self::AwaitingDecision,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TrialStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TrialStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TrialStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TrialStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TrialStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TrialStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
