// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a period's usage is rounded once divided by `factor`: `up`, `down`, `nearest` (halves
/// away from zero), `nearest_half` (to the nearest 0.5), `nearest_decile` (to the nearest 0.1),
/// or `none` (kept as divided).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Rounding {
    Up,
    Down,
    Nearest,
    NearestHalf,
    NearestDecile,
    None,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Rounding {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Nearest => "nearest",
            Self::NearestHalf => "nearest_half",
            Self::NearestDecile => "nearest_decile",
            Self::None => "none",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Rounding {
    fn from(value: &str) -> Self {
        match value {
            "up" => Self::Up,
            "down" => Self::Down,
            "nearest" => Self::Nearest,
            "nearest_half" => Self::NearestHalf,
            "nearest_decile" => Self::NearestDecile,
            "none" => Self::None,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Rounding {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Rounding {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Rounding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Rounding {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Rounding {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Rounding {
    fn encode(&self) -> String {
        self.to_string()
    }
}
