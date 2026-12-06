// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    phase_credit::PhaseCredit, phase_discount::PhaseDiscount, phase_entitlement::PhaseEntitlement,
};
use crate::models::codec;

/// A promotion over a phase, as written.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PhasePromotion {
    Discount(PhaseDiscount),
    Credit(PhaseCredit),
    Entitlement(PhaseEntitlement),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl PhasePromotion {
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

impl From<PhaseDiscount> for PhasePromotion {
    fn from(value: PhaseDiscount) -> Self {
        Self::Discount(value)
    }
}

impl From<PhaseCredit> for PhasePromotion {
    fn from(value: PhaseCredit) -> Self {
        Self::Credit(value)
    }
}

impl From<PhaseEntitlement> for PhasePromotion {
    fn from(value: PhaseEntitlement) -> Self {
        Self::Entitlement(value)
    }
}

impl Serialize for PhasePromotion {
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

impl<'de> Deserialize<'de> for PhasePromotion {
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
