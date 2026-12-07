// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where the subscription is in its life: `pending_activation` before its start, or waiting for
/// its checkout or a manual activation; `trial_active` in its trial; `active` billing;
/// `trial_expired` a free trial ended without the checkout that starts billing; `cancelled`
/// ended by a cancellation; `aborted` cancelled before it was ever active; `completed` ended on
/// its end date.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SubscriptionStatus {
    PendingActivation,
    TrialActive,
    Active,
    TrialExpired,
    Cancelled,
    Aborted,
    Completed,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SubscriptionStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::PendingActivation => "pending_activation",
            Self::TrialActive => "trial_active",
            Self::Active => "active",
            Self::TrialExpired => "trial_expired",
            Self::Cancelled => "cancelled",
            Self::Aborted => "aborted",
            Self::Completed => "completed",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SubscriptionStatus {
    fn from(value: &str) -> Self {
        match value {
            "pending_activation" => Self::PendingActivation,
            "trial_active" => Self::TrialActive,
            "active" => Self::Active,
            "trial_expired" => Self::TrialExpired,
            "cancelled" => Self::Cancelled,
            "aborted" => Self::Aborted,
            "completed" => Self::Completed,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SubscriptionStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SubscriptionStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SubscriptionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SubscriptionStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SubscriptionStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SubscriptionStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
