// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// When a decrease of a subscription's count takes effect: `at_period_end` (the default), the
/// count billed until the next renewal; `immediately`, the unused time given back.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OnDecrease {
    AtPeriodEnd,
    Immediately,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OnDecrease {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AtPeriodEnd => "at_period_end",
            Self::Immediately => "immediately",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OnDecrease {
    fn from(value: &str) -> Self {
        match value {
            "at_period_end" => Self::AtPeriodEnd,
            "immediately" => Self::Immediately,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OnDecrease {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OnDecrease {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OnDecrease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OnDecrease {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OnDecrease {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OnDecrease {
    fn encode(&self) -> String {
        self.to_string()
    }
}
