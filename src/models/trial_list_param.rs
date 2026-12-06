// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The trials a list narrows to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TrialListParam {
    Ending,
    AwaitingDecision,
    AwaitingPayment,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TrialListParam {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ending => "ending",
            Self::AwaitingDecision => "awaiting_decision",
            Self::AwaitingPayment => "awaiting_payment",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TrialListParam {
    fn from(value: &str) -> Self {
        match value {
            "ending" => Self::Ending,
            "awaiting_decision" => Self::AwaitingDecision,
            "awaiting_payment" => Self::AwaitingPayment,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TrialListParam {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TrialListParam {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TrialListParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TrialListParam {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TrialListParam {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TrialListParam {
    fn encode(&self) -> String {
        self.to_string()
    }
}
