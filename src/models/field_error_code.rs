// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a field is refused. New codes may be added without a new `Meteroid-Version`: a client
/// reads one it does not know as `invalid`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FieldErrorCode {
    Required,
    Invalid,
    Unknown,
    NotFound,
    Archived,
    Ambiguous,
    Duplicate,
    NotExpressible,
    PresetConflict,
    WhenRefused,
    NotRedeemable,
    AlreadyRedeemed,
    AlreadyApplied,
    NotEligible,
    NotApplicable,
    /// A value this version of the SDK does not know yet.
    Other(String),
}

impl FieldErrorCode {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Required => "required",
            Self::Invalid => "invalid",
            Self::Unknown => "unknown",
            Self::NotFound => "not_found",
            Self::Archived => "archived",
            Self::Ambiguous => "ambiguous",
            Self::Duplicate => "duplicate",
            Self::NotExpressible => "not_expressible",
            Self::PresetConflict => "preset_conflict",
            Self::WhenRefused => "when_refused",
            Self::NotRedeemable => "not_redeemable",
            Self::AlreadyRedeemed => "already_redeemed",
            Self::AlreadyApplied => "already_applied",
            Self::NotEligible => "not_eligible",
            Self::NotApplicable => "not_applicable",
            Self::Other(value) => value,
        }
    }
}

impl From<&str> for FieldErrorCode {
    fn from(value: &str) -> Self {
        match value {
            "required" => Self::Required,
            "invalid" => Self::Invalid,
            "unknown" => Self::Unknown,
            "not_found" => Self::NotFound,
            "archived" => Self::Archived,
            "ambiguous" => Self::Ambiguous,
            "duplicate" => Self::Duplicate,
            "not_expressible" => Self::NotExpressible,
            "preset_conflict" => Self::PresetConflict,
            "when_refused" => Self::WhenRefused,
            "not_redeemable" => Self::NotRedeemable,
            "already_redeemed" => Self::AlreadyRedeemed,
            "already_applied" => Self::AlreadyApplied,
            "not_eligible" => Self::NotEligible,
            "not_applicable" => Self::NotApplicable,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl From<String> for FieldErrorCode {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for FieldErrorCode {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for FieldErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for FieldErrorCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for FieldErrorCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for FieldErrorCode {
    fn encode(&self) -> String {
        self.to_string()
    }
}
