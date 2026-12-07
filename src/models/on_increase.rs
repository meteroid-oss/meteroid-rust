// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// When an increase of a subscription's count takes effect: `immediately` (the default), billed
/// as the change's collection mode says; `next_period`, from the next renewal, nothing billed
/// now.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OnIncrease {
    Immediately,
    NextPeriod,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OnIncrease {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Immediately => "immediately",
            Self::NextPeriod => "next_period",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OnIncrease {
    fn from(value: &str) -> Self {
        match value {
            "immediately" => Self::Immediately,
            "next_period" => Self::NextPeriod,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OnIncrease {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OnIncrease {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OnIncrease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OnIncrease {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OnIncrease {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OnIncrease {
    fn encode(&self) -> String {
        self.to_string()
    }
}
