// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    custom_minimum::CustomMinimum, minimum_of_the_plan::MinimumOfThePlan, no_minimum::NoMinimum,
};
use crate::models::codec;

/// The floor on what a new subscription is billed each period: its plan's (`plan`), none
/// (`none`), or its own (`custom`, Enterprise).
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SubscriptionMinimumInput {
    Plan(MinimumOfThePlan),
    None(NoMinimum),
    Custom(CustomMinimum),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl SubscriptionMinimumInput {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Plan(_) => Some("plan"),
            Self::None(_) => Some("none"),
            Self::Custom(_) => Some("custom"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<MinimumOfThePlan> for SubscriptionMinimumInput {
    fn from(value: MinimumOfThePlan) -> Self {
        Self::Plan(value)
    }
}

impl From<NoMinimum> for SubscriptionMinimumInput {
    fn from(value: NoMinimum) -> Self {
        Self::None(value)
    }
}

impl From<CustomMinimum> for SubscriptionMinimumInput {
    fn from(value: CustomMinimum) -> Self {
        Self::Custom(value)
    }
}

impl Serialize for SubscriptionMinimumInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Plan(value) => codec::internally_tagged(serializer, "type", "plan", value),
            Self::None(value) => codec::internally_tagged(serializer, "type", "none", value),
            Self::Custom(value) => codec::internally_tagged(serializer, "type", "custom", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for SubscriptionMinimumInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "plan" => Self::Plan(codec::from_value(value)?),
            "none" => Self::None(codec::from_value(value)?),
            "custom" => Self::Custom(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
