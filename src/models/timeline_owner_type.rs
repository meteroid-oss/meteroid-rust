// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a timeline entry is of.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TimelineOwnerType {
    Phase,
    Item,
    Renewal,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TimelineOwnerType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Phase => "phase",
            Self::Item => "item",
            Self::Renewal => "renewal",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TimelineOwnerType {
    fn from(value: &str) -> Self {
        match value {
            "phase" => Self::Phase,
            "item" => Self::Item,
            "renewal" => Self::Renewal,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TimelineOwnerType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TimelineOwnerType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TimelineOwnerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TimelineOwnerType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TimelineOwnerType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TimelineOwnerType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
