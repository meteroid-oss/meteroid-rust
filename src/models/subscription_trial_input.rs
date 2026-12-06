// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{custom_trial::CustomTrial, no_trial::NoTrial};
use crate::models::codec;

/// The trial a new subscription starts with in place of the chosen offer's: none, or one of its
/// own terms. The offer's grants are given either way. A trial is free.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SubscriptionTrialInput {
    None(NoTrial),
    Custom(Box<CustomTrial>),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl SubscriptionTrialInput {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::None(_) => Some("none"),
            Self::Custom(_) => Some("custom"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<NoTrial> for SubscriptionTrialInput {
    fn from(value: NoTrial) -> Self {
        Self::None(value)
    }
}

impl From<CustomTrial> for SubscriptionTrialInput {
    fn from(value: CustomTrial) -> Self {
        Self::Custom(Box::new(value))
    }
}

impl Serialize for SubscriptionTrialInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::None(value) => codec::internally_tagged(serializer, "type", "none", value),
            Self::Custom(value) => codec::internally_tagged(serializer, "type", "custom", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for SubscriptionTrialInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "none" => Self::None(codec::from_value(value)?),
            "custom" => Self::Custom(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
