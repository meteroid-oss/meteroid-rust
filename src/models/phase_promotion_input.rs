// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    phase_credit_input::PhaseCreditInput, phase_discount_input::PhaseDiscountInput,
    phase_entitlement_input::PhaseEntitlementInput,
};
use crate::models::codec;

/// A promotion over a phase, from its start, for `months` or the whole phase: a `discount`,
/// promotional `credit` or an `entitlement`. An add-on over a phase is one of its `add_ons`,
/// never a promotion.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PhasePromotionInput {
    Discount(PhaseDiscountInput),
    Credit(PhaseCreditInput),
    Entitlement(PhaseEntitlementInput),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl PhasePromotionInput {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Discount(_) => Some("discount"),
            Self::Credit(_) => Some("credit"),
            Self::Entitlement(_) => Some("entitlement"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<PhaseDiscountInput> for PhasePromotionInput {
    fn from(value: PhaseDiscountInput) -> Self {
        Self::Discount(value)
    }
}

impl From<PhaseCreditInput> for PhasePromotionInput {
    fn from(value: PhaseCreditInput) -> Self {
        Self::Credit(value)
    }
}

impl From<PhaseEntitlementInput> for PhasePromotionInput {
    fn from(value: PhaseEntitlementInput) -> Self {
        Self::Entitlement(value)
    }
}

impl Serialize for PhasePromotionInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Discount(value) => {
                codec::internally_tagged(serializer, "type", "discount", value)
            }
            Self::Credit(value) => codec::internally_tagged(serializer, "type", "credit", value),
            Self::Entitlement(value) => {
                codec::internally_tagged(serializer, "type", "entitlement", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for PhasePromotionInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "discount" => Self::Discount(codec::from_value(value)?),
            "credit" => Self::Credit(codec::from_value(value)?),
            "entitlement" => Self::Entitlement(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
