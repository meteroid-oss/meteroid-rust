// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a scheduled change does: `plan_change` moves the subscription to another plan, option
/// or version; `cancellation` ends it; `amendment` adds or removes charges and add-ons.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ScheduledChangeType {
    PlanChange,
    Cancellation,
    Amendment,
    Phase,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl ScheduledChangeType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::PlanChange => "plan_change",
            Self::Cancellation => "cancellation",
            Self::Amendment => "amendment",
            Self::Phase => "phase",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for ScheduledChangeType {
    fn from(value: &str) -> Self {
        match value {
            "plan_change" => Self::PlanChange,
            "cancellation" => Self::Cancellation,
            "amendment" => Self::Amendment,
            "phase" => Self::Phase,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ScheduledChangeType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for ScheduledChangeType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for ScheduledChangeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ScheduledChangeType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ScheduledChangeType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for ScheduledChangeType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
