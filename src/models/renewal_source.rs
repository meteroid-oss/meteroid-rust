// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What dates the renewal: the contract term, an annual or semiannual period, an end date, or a
/// scheduled cancellation.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RenewalSource {
    Term,
    Period,
    EndDate,
    Cancellation,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RenewalSource {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Term => "TERM",
            Self::Period => "PERIOD",
            Self::EndDate => "END_DATE",
            Self::Cancellation => "CANCELLATION",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RenewalSource {
    fn from(value: &str) -> Self {
        match value {
            "TERM" => Self::Term,
            "PERIOD" => Self::Period,
            "END_DATE" => Self::EndDate,
            "CANCELLATION" => Self::Cancellation,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RenewalSource {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RenewalSource {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RenewalSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RenewalSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RenewalSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RenewalSource {
    fn encode(&self) -> String {
        self.to_string()
    }
}
