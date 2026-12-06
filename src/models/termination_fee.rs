// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{fixed_termination_fee::FixedTerminationFee, remaining_term_fee::RemainingTermFee};
use crate::models::codec;

/// The early-termination fee: `fixed`, an amount; `percent_of_remaining`, a percent of the fixed
/// fees left to the term's end.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TerminationFee {
    Fixed(FixedTerminationFee),
    PercentOfRemaining(RemainingTermFee),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl TerminationFee {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Fixed(_) => Some("fixed"),
            Self::PercentOfRemaining(_) => Some("percent_of_remaining"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<FixedTerminationFee> for TerminationFee {
    fn from(value: FixedTerminationFee) -> Self {
        Self::Fixed(value)
    }
}

impl From<RemainingTermFee> for TerminationFee {
    fn from(value: RemainingTermFee) -> Self {
        Self::PercentOfRemaining(value)
    }
}

impl Serialize for TerminationFee {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fixed(value) => codec::internally_tagged(serializer, "type", "fixed", value),
            Self::PercentOfRemaining(value) => {
                codec::internally_tagged(serializer, "type", "percent_of_remaining", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for TerminationFee {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "fixed" => Self::Fixed(codec::from_value(value)?),
            "percent_of_remaining" => Self::PercentOfRemaining(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
