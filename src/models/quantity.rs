// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    fixed_quantity::FixedQuantity, managed_quantity_ref::ManagedQuantityRef,
    metered_quantity::MeteredQuantity,
};
use crate::models::codec;

/// How many units a charge bills, by `type`: `fixed`, a count set on the plan; `managed`, a
/// count each subscription holds and changes (seats); `metered`, the usage a metric measures.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Quantity {
    Fixed(FixedQuantity),
    Managed(ManagedQuantityRef),
    Metered(MeteredQuantity),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl Quantity {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Fixed(_) => Some("fixed"),
            Self::Managed(_) => Some("managed"),
            Self::Metered(_) => Some("metered"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<FixedQuantity> for Quantity {
    fn from(value: FixedQuantity) -> Self {
        Self::Fixed(value)
    }
}

impl From<ManagedQuantityRef> for Quantity {
    fn from(value: ManagedQuantityRef) -> Self {
        Self::Managed(value)
    }
}

impl From<MeteredQuantity> for Quantity {
    fn from(value: MeteredQuantity) -> Self {
        Self::Metered(value)
    }
}

impl Serialize for Quantity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Fixed(value) => codec::internally_tagged(serializer, "type", "fixed", value),
            Self::Managed(value) => codec::internally_tagged(serializer, "type", "managed", value),
            Self::Metered(value) => codec::internally_tagged(serializer, "type", "metered", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Quantity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "fixed" => Self::Fixed(codec::from_value(value)?),
            "managed" => Self::Managed(codec::from_value(value)?),
            "metered" => Self::Metered(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
