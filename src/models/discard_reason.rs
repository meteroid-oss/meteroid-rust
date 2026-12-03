// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DiscardReason {
    ReplacedByHigherTier,
    LostWithinTier,
    NoEffect,
    NoBaseOnLevel,
    EffectNotAllowed,
    ConditionNotMet,
    NotInEffect,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl DiscardReason {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ReplacedByHigherTier => "REPLACED_BY_HIGHER_TIER",
            Self::LostWithinTier => "LOST_WITHIN_TIER",
            Self::NoEffect => "NO_EFFECT",
            Self::NoBaseOnLevel => "NO_BASE_ON_LEVEL",
            Self::EffectNotAllowed => "EFFECT_NOT_ALLOWED",
            Self::ConditionNotMet => "CONDITION_NOT_MET",
            Self::NotInEffect => "NOT_IN_EFFECT",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for DiscardReason {
    fn from(value: &str) -> Self {
        match value {
            "REPLACED_BY_HIGHER_TIER" => Self::ReplacedByHigherTier,
            "LOST_WITHIN_TIER" => Self::LostWithinTier,
            "NO_EFFECT" => Self::NoEffect,
            "NO_BASE_ON_LEVEL" => Self::NoBaseOnLevel,
            "EFFECT_NOT_ALLOWED" => Self::EffectNotAllowed,
            "CONDITION_NOT_MET" => Self::ConditionNotMet,
            "NOT_IN_EFFECT" => Self::NotInEffect,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for DiscardReason {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for DiscardReason {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for DiscardReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for DiscardReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for DiscardReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for DiscardReason {
    fn encode(&self) -> String {
        self.to_string()
    }
}
