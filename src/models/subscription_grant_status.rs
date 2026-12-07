// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a subscription's grant stands: `scheduled` its window, or the subscription, has not
/// started; `active`; `ended` its window is over, it was ended early, or it ended with the
/// subscription; `withdrawn` the subscription never started.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SubscriptionGrantStatus {
    Scheduled,
    Active,
    Ended,
    Withdrawn,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SubscriptionGrantStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Active => "active",
            Self::Ended => "ended",
            Self::Withdrawn => "withdrawn",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SubscriptionGrantStatus {
    fn from(value: &str) -> Self {
        match value {
            "scheduled" => Self::Scheduled,
            "active" => Self::Active,
            "ended" => Self::Ended,
            "withdrawn" => Self::Withdrawn,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SubscriptionGrantStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SubscriptionGrantStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SubscriptionGrantStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SubscriptionGrantStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SubscriptionGrantStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SubscriptionGrantStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
