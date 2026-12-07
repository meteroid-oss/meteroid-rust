// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// When in its period a charge bills: `advance`, at the start of the period it pays for;
/// `arrears`, at the end, for what it used.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Billing {
    Advance,
    Arrears,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Billing {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Advance => "advance",
            Self::Arrears => "arrears",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Billing {
    fn from(value: &str) -> Self {
        match value {
            "advance" => Self::Advance,
            "arrears" => Self::Arrears,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Billing {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Billing {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Billing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Billing {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Billing {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Billing {
    fn encode(&self) -> String {
        self.to_string()
    }
}
