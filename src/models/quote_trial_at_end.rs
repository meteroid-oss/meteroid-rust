// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{trial_awaits_decision::TrialAwaitsDecision, trial_converts::TrialConverts};
use crate::models::codec;

/// What the quoted trial's end does: `convert`, billing starts; `decide`, nothing is billed
/// until the trial is ended, extended or the subscription cancelled.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum QuoteTrialAtEnd {
    Convert(TrialConverts),
    Decide(TrialAwaitsDecision),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl QuoteTrialAtEnd {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Convert(_) => Some("convert"),
            Self::Decide(_) => Some("decide"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<TrialConverts> for QuoteTrialAtEnd {
    fn from(value: TrialConverts) -> Self {
        Self::Convert(value)
    }
}

impl From<TrialAwaitsDecision> for QuoteTrialAtEnd {
    fn from(value: TrialAwaitsDecision) -> Self {
        Self::Decide(value)
    }
}

impl Serialize for QuoteTrialAtEnd {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Convert(value) => codec::internally_tagged(serializer, "type", "convert", value),
            Self::Decide(value) => codec::internally_tagged(serializer, "type", "decide", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for QuoteTrialAtEnd {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "convert" => Self::Convert(codec::from_value(value)?),
            "decide" => Self::Decide(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
