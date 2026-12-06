// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How the charge a line bills recurs: `recurring`, a fee every period (a rate, seats, a
/// usage level's fee); `usage`, what the period's usage billed (a level's overage); `one_time`,
/// billed once.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LineBilling {
    Recurring,
    Usage,
    OneTime,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl LineBilling {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Recurring => "recurring",
            Self::Usage => "usage",
            Self::OneTime => "one_time",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for LineBilling {
    fn from(value: &str) -> Self {
        match value {
            "recurring" => Self::Recurring,
            "usage" => Self::Usage,
            "one_time" => Self::OneTime,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for LineBilling {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for LineBilling {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for LineBilling {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for LineBilling {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for LineBilling {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for LineBilling {
    fn encode(&self) -> String {
        self.to_string()
    }
}
