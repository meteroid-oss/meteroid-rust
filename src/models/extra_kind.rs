// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What an item of a card prices: `base`, the fixed fees billed on the card's period, summed;
/// `per_seat`, per seat of a managed quantity; `usage`, metered usage; `one_time`, a fee billed
/// once; `credit_pack`, a pack of credit; `recurring`, a fixed fee billed on its own period.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ExtraKind {
    Base,
    PerSeat,
    Usage,
    OneTime,
    CreditPack,
    Recurring,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl ExtraKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Base => "base",
            Self::PerSeat => "per_seat",
            Self::Usage => "usage",
            Self::OneTime => "one_time",
            Self::CreditPack => "credit_pack",
            Self::Recurring => "recurring",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for ExtraKind {
    fn from(value: &str) -> Self {
        match value {
            "base" => Self::Base,
            "per_seat" => Self::PerSeat,
            "usage" => Self::Usage,
            "one_time" => Self::OneTime,
            "credit_pack" => Self::CreditPack,
            "recurring" => Self::Recurring,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ExtraKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for ExtraKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for ExtraKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ExtraKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ExtraKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for ExtraKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
