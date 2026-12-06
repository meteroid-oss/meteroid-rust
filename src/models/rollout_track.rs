// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// When it moves: `at_renewal`, `term_end` (a contract, by its renewal), `ramp` (half of each
/// price change on a renewal, all of it on the next), `delayed` (over the shock line), `pay_less`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutTrack {
    AtRenewal,
    TermEnd,
    Ramp,
    Delayed,
    PayLess,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutTrack {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::AtRenewal => "at_renewal",
            Self::TermEnd => "term_end",
            Self::Ramp => "ramp",
            Self::Delayed => "delayed",
            Self::PayLess => "pay_less",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutTrack {
    fn from(value: &str) -> Self {
        match value {
            "at_renewal" => Self::AtRenewal,
            "term_end" => Self::TermEnd,
            "ramp" => Self::Ramp,
            "delayed" => Self::Delayed,
            "pay_less" => Self::PayLess,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutTrack {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutTrack {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutTrack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutTrack {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutTrack {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutTrack {
    fn encode(&self) -> String {
        self.to_string()
    }
}
