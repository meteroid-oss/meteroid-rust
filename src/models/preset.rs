// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Shorthand filling `quantity` and `timing`; an explicit one contradicting it is refused
/// (`preset_conflict`). `flat_fee`, `seats` and `usage_levels` bill in advance, `usage` in
/// arrears, `one_time` once; a `credit_pack`'s price buys its `grant`. In responses, a hint.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Preset {
    FlatFee,
    Seats,
    Usage,
    UsageLevels,
    OneTime,
    CreditPack,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Preset {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::FlatFee => "flat_fee",
            Self::Seats => "seats",
            Self::Usage => "usage",
            Self::UsageLevels => "usage_levels",
            Self::OneTime => "one_time",
            Self::CreditPack => "credit_pack",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Preset {
    fn from(value: &str) -> Self {
        match value {
            "flat_fee" => Self::FlatFee,
            "seats" => Self::Seats,
            "usage" => Self::Usage,
            "usage_levels" => Self::UsageLevels,
            "one_time" => Self::OneTime,
            "credit_pack" => Self::CreditPack,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Preset {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Preset {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Preset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Preset {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Preset {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Preset {
    fn encode(&self) -> String {
        self.to_string()
    }
}
