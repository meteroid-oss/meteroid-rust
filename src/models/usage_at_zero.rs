// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a customer's usage does once the credit it can use runs out, in the words of a feature's
/// `at_limit`: what each subscription's plan says, or for this customer always refused at zero or
/// always invoiced past it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum UsageAtZero {
    FollowPlan,
    DenyNew,
    AllowAndBill,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl UsageAtZero {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::FollowPlan => "follow_plan",
            Self::DenyNew => "deny_new",
            Self::AllowAndBill => "allow_and_bill",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for UsageAtZero {
    fn from(value: &str) -> Self {
        match value {
            "follow_plan" => Self::FollowPlan,
            "deny_new" => Self::DenyNew,
            "allow_and_bill" => Self::AllowAndBill,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for UsageAtZero {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for UsageAtZero {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for UsageAtZero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for UsageAtZero {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for UsageAtZero {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for UsageAtZero {
    fn encode(&self) -> String {
        self.to_string()
    }
}
