// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a change does to an entry of the timeline.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TimelineChangeEffect {
    Kept,
    Inactive,
    Prorated,
    Dropped,
    SwitchReplaced,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TimelineChangeEffect {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Kept => "kept",
            Self::Inactive => "inactive",
            Self::Prorated => "prorated",
            Self::Dropped => "dropped",
            Self::SwitchReplaced => "switch_replaced",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TimelineChangeEffect {
    fn from(value: &str) -> Self {
        match value {
            "kept" => Self::Kept,
            "inactive" => Self::Inactive,
            "prorated" => Self::Prorated,
            "dropped" => Self::Dropped,
            "switch_replaced" => Self::SwitchReplaced,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TimelineChangeEffect {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TimelineChangeEffect {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TimelineChangeEffect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TimelineChangeEffect {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TimelineChangeEffect {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TimelineChangeEffect {
    fn encode(&self) -> String {
        self.to_string()
    }
}
