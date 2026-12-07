// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    trial_awaits_decision::TrialAwaitsDecision, trial_cancels::TrialCancels,
    trial_converts::TrialConverts, trial_switches::TrialSwitches,
};
use crate::models::codec;

/// What a trial's end does: `convert` billing starts; `decide` nothing is billed until the trial
/// is ended, extended or cancelled; `cancel` the subscription ends; `switch` it moves to a plan.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TrialAtEnd {
    Convert(TrialConverts),
    Decide(TrialAwaitsDecision),
    Cancel(TrialCancels),
    Switch(TrialSwitches),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl TrialAtEnd {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Convert(_) => Some("convert"),
            Self::Decide(_) => Some("decide"),
            Self::Cancel(_) => Some("cancel"),
            Self::Switch(_) => Some("switch"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<TrialConverts> for TrialAtEnd {
    fn from(value: TrialConverts) -> Self {
        Self::Convert(value)
    }
}

impl From<TrialAwaitsDecision> for TrialAtEnd {
    fn from(value: TrialAwaitsDecision) -> Self {
        Self::Decide(value)
    }
}

impl From<TrialCancels> for TrialAtEnd {
    fn from(value: TrialCancels) -> Self {
        Self::Cancel(value)
    }
}

impl From<TrialSwitches> for TrialAtEnd {
    fn from(value: TrialSwitches) -> Self {
        Self::Switch(value)
    }
}

impl Serialize for TrialAtEnd {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Convert(value) => codec::internally_tagged(serializer, "type", "convert", value),
            Self::Decide(value) => codec::internally_tagged(serializer, "type", "decide", value),
            Self::Cancel(value) => codec::internally_tagged(serializer, "type", "cancel", value),
            Self::Switch(value) => codec::internally_tagged(serializer, "type", "switch", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for TrialAtEnd {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "convert" => Self::Convert(codec::from_value(value)?),
            "decide" => Self::Decide(codec::from_value(value)?),
            "cancel" => Self::Cancel(codec::from_value(value)?),
            "switch" => Self::Switch(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
