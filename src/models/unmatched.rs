// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What happens to usage no rate matches: `hold` (the default), the invoice waits until the
/// usage is rated; `ignore`, the usage is left unbilled.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Unmatched {
    Hold,
    Ignore,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Unmatched {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Hold => "hold",
            Self::Ignore => "ignore",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Unmatched {
    fn from(value: &str) -> Self {
        match value {
            "hold" => Self::Hold,
            "ignore" => Self::Ignore,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Unmatched {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Unmatched {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Unmatched {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Unmatched {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Unmatched {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Unmatched {
    fn encode(&self) -> String {
        self.to_string()
    }
}
