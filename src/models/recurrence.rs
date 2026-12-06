// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Whether a charge bills each period (`recurring`) or once, on the first invoice (`one_time`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Recurrence {
    Recurring,
    OneTime,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Recurrence {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Recurring => "recurring",
            Self::OneTime => "one_time",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Recurrence {
    fn from(value: &str) -> Self {
        match value {
            "recurring" => Self::Recurring,
            "one_time" => Self::OneTime,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Recurrence {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Recurrence {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Recurrence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Recurrence {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Recurrence {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Recurrence {
    fn encode(&self) -> String {
        self.to_string()
    }
}
