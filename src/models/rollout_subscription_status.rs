// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a subscription of a rollout stands: `preparing` its proposal, `ready` to be written,
/// `left_out` or `blocked` with why, `written` on it, `applied`, `changed` since scheduled,
/// `withdrawn`, `superseded`, or `failed`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutSubscriptionStatus {
    Preparing,
    Ready,
    LeftOut,
    Blocked,
    Written,
    Applied,
    Changed,
    Withdrawn,
    Superseded,
    Failed,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutSubscriptionStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Preparing => "preparing",
            Self::Ready => "ready",
            Self::LeftOut => "left_out",
            Self::Blocked => "blocked",
            Self::Written => "written",
            Self::Applied => "applied",
            Self::Changed => "changed",
            Self::Withdrawn => "withdrawn",
            Self::Superseded => "superseded",
            Self::Failed => "failed",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutSubscriptionStatus {
    fn from(value: &str) -> Self {
        match value {
            "preparing" => Self::Preparing,
            "ready" => Self::Ready,
            "left_out" => Self::LeftOut,
            "blocked" => Self::Blocked,
            "written" => Self::Written,
            "applied" => Self::Applied,
            "changed" => Self::Changed,
            "withdrawn" => Self::Withdrawn,
            "superseded" => Self::Superseded,
            "failed" => Self::Failed,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutSubscriptionStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutSubscriptionStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutSubscriptionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutSubscriptionStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutSubscriptionStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutSubscriptionStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
