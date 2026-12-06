// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    timeline_op_add_add_on_variant::TimelineOpAddAddOnVariant,
    timeline_op_add_discount_variant::TimelineOpAddDiscountVariant,
    timeline_op_remove_variant::TimelineOpRemoveVariant,
    timeline_op_set_phases_variant::TimelineOpSetPhasesVariant,
    timeline_op_set_term_variant::TimelineOpSetTermVariant,
};
use crate::models::codec;

/// One edit of a batch, applied in order; the first refused refuses the batch.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TimelineOp {
    SetPhases(TimelineOpSetPhasesVariant),
    AddAddOn(TimelineOpAddAddOnVariant),
    AddDiscount(TimelineOpAddDiscountVariant),
    Remove(TimelineOpRemoveVariant),
    SetTerm(TimelineOpSetTermVariant),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl TimelineOp {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::SetPhases(_) => Some("set_phases"),
            Self::AddAddOn(_) => Some("add_add_on"),
            Self::AddDiscount(_) => Some("add_discount"),
            Self::Remove(_) => Some("remove"),
            Self::SetTerm(_) => Some("set_term"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<TimelineOpSetPhasesVariant> for TimelineOp {
    fn from(value: TimelineOpSetPhasesVariant) -> Self {
        Self::SetPhases(value)
    }
}

impl From<TimelineOpAddAddOnVariant> for TimelineOp {
    fn from(value: TimelineOpAddAddOnVariant) -> Self {
        Self::AddAddOn(value)
    }
}

impl From<TimelineOpAddDiscountVariant> for TimelineOp {
    fn from(value: TimelineOpAddDiscountVariant) -> Self {
        Self::AddDiscount(value)
    }
}

impl From<TimelineOpRemoveVariant> for TimelineOp {
    fn from(value: TimelineOpRemoveVariant) -> Self {
        Self::Remove(value)
    }
}

impl From<TimelineOpSetTermVariant> for TimelineOp {
    fn from(value: TimelineOpSetTermVariant) -> Self {
        Self::SetTerm(value)
    }
}

impl Serialize for TimelineOp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SetPhases(value) => {
                codec::internally_tagged(serializer, "type", "set_phases", value)
            }
            Self::AddAddOn(value) => {
                codec::internally_tagged(serializer, "type", "add_add_on", value)
            }
            Self::AddDiscount(value) => {
                codec::internally_tagged(serializer, "type", "add_discount", value)
            }
            Self::Remove(value) => codec::internally_tagged(serializer, "type", "remove", value),
            Self::SetTerm(value) => codec::internally_tagged(serializer, "type", "set_term", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for TimelineOp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "set_phases" => Self::SetPhases(codec::from_value(value)?),
            "add_add_on" => Self::AddAddOn(codec::from_value(value)?),
            "add_discount" => Self::AddDiscount(codec::from_value(value)?),
            "remove" => Self::Remove(codec::from_value(value)?),
            "set_term" => Self::SetTerm(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
