// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a credit note is: `draft`, not issued yet, its credit not applied; `finalized`, issued,
/// its credit applied as its `type` says; `voided`, cancelled.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CreditNoteStatus {
    Draft,
    Finalized,
    Voided,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CreditNoteStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Draft => "draft",
            Self::Finalized => "finalized",
            Self::Voided => "voided",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CreditNoteStatus {
    fn from(value: &str) -> Self {
        match value {
            "draft" => Self::Draft,
            "finalized" => Self::Finalized,
            "voided" => Self::Voided,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CreditNoteStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CreditNoteStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CreditNoteStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CreditNoteStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CreditNoteStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CreditNoteStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
