// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a grant ended: `withdrawn` its subscription never started; `subscription_ended` its
/// subscription ended; `window_ended` its window is over; `revoked` ended early on request;
/// `plan_changed` its subscription moved off the plans its coupon is restricted to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OfferGrantEndReason {
    Withdrawn,
    SubscriptionEnded,
    WindowEnded,
    Revoked,
    PlanChanged,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OfferGrantEndReason {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Withdrawn => "withdrawn",
            Self::SubscriptionEnded => "subscription_ended",
            Self::WindowEnded => "window_ended",
            Self::Revoked => "revoked",
            Self::PlanChanged => "plan_changed",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OfferGrantEndReason {
    fn from(value: &str) -> Self {
        match value {
            "withdrawn" => Self::Withdrawn,
            "subscription_ended" => Self::SubscriptionEnded,
            "window_ended" => Self::WindowEnded,
            "revoked" => Self::Revoked,
            "plan_changed" => Self::PlanChanged,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OfferGrantEndReason {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OfferGrantEndReason {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OfferGrantEndReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OfferGrantEndReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OfferGrantEndReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OfferGrantEndReason {
    fn encode(&self) -> String {
        self.to_string()
    }
}
