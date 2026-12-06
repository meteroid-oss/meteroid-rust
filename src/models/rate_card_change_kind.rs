// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a change of a rate card was: `created`, `rates_set` (a batch of rates and removals),
/// `updated` (renamed, or what unmatched usage does changed), `archived` or `unarchived`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RateCardChangeKind {
    Created,
    RatesSet,
    Updated,
    Archived,
    Unarchived,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RateCardChangeKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Created => "created",
            Self::RatesSet => "rates_set",
            Self::Updated => "updated",
            Self::Archived => "archived",
            Self::Unarchived => "unarchived",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RateCardChangeKind {
    fn from(value: &str) -> Self {
        match value {
            "created" => Self::Created,
            "rates_set" => Self::RatesSet,
            "updated" => Self::Updated,
            "archived" => Self::Archived,
            "unarchived" => Self::Unarchived,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RateCardChangeKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RateCardChangeKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RateCardChangeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RateCardChangeKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RateCardChangeKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RateCardChangeKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
