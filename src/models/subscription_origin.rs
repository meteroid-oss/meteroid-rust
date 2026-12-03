// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What created a subscription, on a `subscription.created` it was not asked for alone.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SubscriptionOrigin {
    SignupPlanBackfill,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SubscriptionOrigin {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::SignupPlanBackfill => "signup_plan_backfill",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SubscriptionOrigin {
    fn from(value: &str) -> Self {
        match value {
            "signup_plan_backfill" => Self::SignupPlanBackfill,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SubscriptionOrigin {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SubscriptionOrigin {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SubscriptionOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SubscriptionOrigin {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SubscriptionOrigin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SubscriptionOrigin {
    fn encode(&self) -> String {
        self.to_string()
    }
}
