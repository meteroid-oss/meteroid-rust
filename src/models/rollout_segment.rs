// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// `sales_led` for a subscription a person sold (its reasons say how), else `self_serve`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutSegment {
    SelfServe,
    SalesLed,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutSegment {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::SelfServe => "self_serve",
            Self::SalesLed => "sales_led",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutSegment {
    fn from(value: &str) -> Self {
        match value {
            "self_serve" => Self::SelfServe,
            "sales_led" => Self::SalesLed,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutSegment {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutSegment {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutSegment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutSegment {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutSegment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutSegment {
    fn encode(&self) -> String {
        self.to_string()
    }
}
