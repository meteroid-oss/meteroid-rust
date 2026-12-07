// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What counts a limit's usage.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LimitCountedBy {
    Events,
    App,
    Credits,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl LimitCountedBy {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Events => "events",
            Self::App => "app",
            Self::Credits => "credits",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for LimitCountedBy {
    fn from(value: &str) -> Self {
        match value {
            "events" => Self::Events,
            "app" => Self::App,
            "credits" => Self::Credits,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for LimitCountedBy {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for LimitCountedBy {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for LimitCountedBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for LimitCountedBy {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for LimitCountedBy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for LimitCountedBy {
    fn encode(&self) -> String {
        self.to_string()
    }
}
