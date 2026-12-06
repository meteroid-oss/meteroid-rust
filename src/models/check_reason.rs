// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why the check, or a level, refuses. When several apply, the first in this list is given.
/// New reasons may be added: treat an unknown one as a refusal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CheckReason {
    ResourceRequired,
    MetricNotFound,
    NotSubscribed,
    NotEntitled,
    UsageUnavailable,
    LimitReached,
    CreditExhausted,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CheckReason {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ResourceRequired => "resource_required",
            Self::MetricNotFound => "metric_not_found",
            Self::NotSubscribed => "not_subscribed",
            Self::NotEntitled => "not_entitled",
            Self::UsageUnavailable => "usage_unavailable",
            Self::LimitReached => "limit_reached",
            Self::CreditExhausted => "credit_exhausted",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CheckReason {
    fn from(value: &str) -> Self {
        match value {
            "resource_required" => Self::ResourceRequired,
            "metric_not_found" => Self::MetricNotFound,
            "not_subscribed" => Self::NotSubscribed,
            "not_entitled" => Self::NotEntitled,
            "usage_unavailable" => Self::UsageUnavailable,
            "limit_reached" => Self::LimitReached,
            "credit_exhausted" => Self::CreditExhausted,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CheckReason {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CheckReason {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CheckReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CheckReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CheckReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CheckReason {
    fn encode(&self) -> String {
        self.to_string()
    }
}
