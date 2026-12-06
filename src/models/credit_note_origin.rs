// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Who issued it, and why: `manual`, an operator's goodwill credit; `correction`, an operator
/// correcting what was billed; `amendment`, `plan_change` and `cancellation`, Meteroid for a
/// subscription change it settled; `late_pack`, a credit pack billed late, given back;
/// `unapplied_change`, a scheduled change that did not apply, given back; `void`, its invoice
/// voided.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CreditNoteOrigin {
    Manual,
    Amendment,
    PlanChange,
    Cancellation,
    LatePack,
    UnappliedChange,
    Void,
    Correction,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CreditNoteOrigin {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Manual => "manual",
            Self::Amendment => "amendment",
            Self::PlanChange => "plan_change",
            Self::Cancellation => "cancellation",
            Self::LatePack => "late_pack",
            Self::UnappliedChange => "unapplied_change",
            Self::Void => "void",
            Self::Correction => "correction",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CreditNoteOrigin {
    fn from(value: &str) -> Self {
        match value {
            "manual" => Self::Manual,
            "amendment" => Self::Amendment,
            "plan_change" => Self::PlanChange,
            "cancellation" => Self::Cancellation,
            "late_pack" => Self::LatePack,
            "unapplied_change" => Self::UnappliedChange,
            "void" => Self::Void,
            "correction" => Self::Correction,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CreditNoteOrigin {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CreditNoteOrigin {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CreditNoteOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CreditNoteOrigin {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CreditNoteOrigin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CreditNoteOrigin {
    fn encode(&self) -> String {
        self.to_string()
    }
}
