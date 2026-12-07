// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Which way a change goes: `downgrade` when any part of it gets less (a cheaper fee, less
/// credit, a shorter cadence, fewer seats, a lower level; a cancellation is one); `upgrade` when
/// a part gets more and none less; `lateral` when none changes either way.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Direction {
    Upgrade,
    Downgrade,
    Lateral,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Direction {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Upgrade => "upgrade",
            Self::Downgrade => "downgrade",
            Self::Lateral => "lateral",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Direction {
    fn from(value: &str) -> Self {
        match value {
            "upgrade" => Self::Upgrade,
            "downgrade" => Self::Downgrade,
            "lateral" => Self::Lateral,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Direction {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Direction {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Direction {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Direction {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Direction {
    fn encode(&self) -> String {
        self.to_string()
    }
}
