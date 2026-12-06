// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    phase_minimum_amount_variant::PhaseMinimumAmountVariant,
    phase_minimum_ended_variant::PhaseMinimumEndedVariant,
    phase_minimum_kept_variant::PhaseMinimumKeptVariant,
};
use crate::models::codec;

/// The minimum commitment a phase bills.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PhaseMinimum {
    Kept(PhaseMinimumKeptVariant),
    Ended(PhaseMinimumEndedVariant),
    Amount(PhaseMinimumAmountVariant),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl PhaseMinimum {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Kept(_) => Some("kept"),
            Self::Ended(_) => Some("ended"),
            Self::Amount(_) => Some("amount"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<PhaseMinimumKeptVariant> for PhaseMinimum {
    fn from(value: PhaseMinimumKeptVariant) -> Self {
        Self::Kept(value)
    }
}

impl From<PhaseMinimumEndedVariant> for PhaseMinimum {
    fn from(value: PhaseMinimumEndedVariant) -> Self {
        Self::Ended(value)
    }
}

impl From<PhaseMinimumAmountVariant> for PhaseMinimum {
    fn from(value: PhaseMinimumAmountVariant) -> Self {
        Self::Amount(value)
    }
}

impl Serialize for PhaseMinimum {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Kept(value) => codec::internally_tagged(serializer, "type", "kept", value),
            Self::Ended(value) => codec::internally_tagged(serializer, "type", "ended", value),
            Self::Amount(value) => codec::internally_tagged(serializer, "type", "amount", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for PhaseMinimum {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "kept" => Self::Kept(codec::from_value(value)?),
            "ended" => Self::Ended(codec::from_value(value)?),
            "amount" => Self::Amount(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
