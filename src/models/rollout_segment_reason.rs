// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutSegmentReason {
    Quote,
    Operator,
    SalesLedPlan,
    Contract,
    Negotiated,
    Owner,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutSegmentReason {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Quote => "quote",
            Self::Operator => "operator",
            Self::SalesLedPlan => "sales_led_plan",
            Self::Contract => "contract",
            Self::Negotiated => "negotiated",
            Self::Owner => "owner",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutSegmentReason {
    fn from(value: &str) -> Self {
        match value {
            "quote" => Self::Quote,
            "operator" => Self::Operator,
            "sales_led_plan" => Self::SalesLedPlan,
            "contract" => Self::Contract,
            "negotiated" => Self::Negotiated,
            "owner" => Self::Owner,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutSegmentReason {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutSegmentReason {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutSegmentReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutSegmentReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutSegmentReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutSegmentReason {
    fn encode(&self) -> String {
        self.to_string()
    }
}
