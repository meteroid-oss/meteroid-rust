// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a trial ended.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TrialEndOutcome {
    Converted,
    Cancelled,
    Switched,
    AwaitingPayment,
    AwaitingDecision,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TrialEndOutcome {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Converted => "CONVERTED",
            Self::Cancelled => "CANCELLED",
            Self::Switched => "SWITCHED",
            Self::AwaitingPayment => "AWAITING_PAYMENT",
            Self::AwaitingDecision => "AWAITING_DECISION",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TrialEndOutcome {
    fn from(value: &str) -> Self {
        match value {
            "CONVERTED" => Self::Converted,
            "CANCELLED" => Self::Cancelled,
            "SWITCHED" => Self::Switched,
            "AWAITING_PAYMENT" => Self::AwaitingPayment,
            "AWAITING_DECISION" => Self::AwaitingDecision,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TrialEndOutcome {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TrialEndOutcome {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TrialEndOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TrialEndOutcome {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TrialEndOutcome {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TrialEndOutcome {
    fn encode(&self) -> String {
        self.to_string()
    }
}
