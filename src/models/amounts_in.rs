// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How events write amounts of money: in whole units (`19.99`), or in the minor unit of the
/// subscription's currency, whatever its number of decimals (`1999` is 19.99 USD, 1999 JPY or
/// 1.999 BHD).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum AmountsIn {
    WholeUnits,
    MinorUnits,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl AmountsIn {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::WholeUnits => "whole_units",
            Self::MinorUnits => "minor_units",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for AmountsIn {
    fn from(value: &str) -> Self {
        match value {
            "whole_units" => Self::WholeUnits,
            "minor_units" => Self::MinorUnits,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for AmountsIn {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for AmountsIn {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for AmountsIn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for AmountsIn {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for AmountsIn {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for AmountsIn {
    fn encode(&self) -> String {
        self.to_string()
    }
}
