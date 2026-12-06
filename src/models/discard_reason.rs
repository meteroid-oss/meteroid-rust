// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a row changed nothing.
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
            Self::ReplacedByHigherTier => "replaced_by_higher_tier",
            Self::LostWithinTier => "lost_within_tier",
            Self::NoEffect => "no_effect",
            Self::NoBaseOnLevel => "no_base_on_level",
            Self::EffectNotAllowed => "effect_not_allowed",
            Self::ConditionNotMet => "condition_not_met",
            Self::NotInEffect => "not_in_effect",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for DiscardReason {
    fn from(value: &str) -> Self {
        match value {
            "replaced_by_higher_tier" => Self::ReplacedByHigherTier,
            "lost_within_tier" => Self::LostWithinTier,
            "no_effect" => Self::NoEffect,
            "no_base_on_level" => Self::NoBaseOnLevel,
            "effect_not_allowed" => Self::EffectNotAllowed,
            "condition_not_met" => Self::ConditionNotMet,
            "not_in_effect" => Self::NotInEffect,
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
