// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    offer_add_on_grant_input::OfferAddOnGrantInput,
    offer_credit_grant_input::OfferCreditGrantInput,
    offer_discount_grant_input::OfferDiscountGrantInput,
    offer_entitlement_grant_input::OfferEntitlementGrantInput,
};
use crate::models::codec;

/// A grant written: a `discount`, promotional `credit`, an `entitlement` or an `add_on`, naming
/// features and add-ons by code or id.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum OfferGrantInput {
    Discount(OfferDiscountGrantInput),
    Credit(OfferCreditGrantInput),
    Entitlement(OfferEntitlementGrantInput),
    AddOn(OfferAddOnGrantInput),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl OfferGrantInput {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Discount(_) => Some("discount"),
            Self::Credit(_) => Some("credit"),
            Self::Entitlement(_) => Some("entitlement"),
            Self::AddOn(_) => Some("add_on"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<OfferDiscountGrantInput> for OfferGrantInput {
    fn from(value: OfferDiscountGrantInput) -> Self {
        Self::Discount(value)
    }
}

impl From<OfferCreditGrantInput> for OfferGrantInput {
    fn from(value: OfferCreditGrantInput) -> Self {
        Self::Credit(value)
    }
}

impl From<OfferEntitlementGrantInput> for OfferGrantInput {
    fn from(value: OfferEntitlementGrantInput) -> Self {
        Self::Entitlement(value)
    }
}

impl From<OfferAddOnGrantInput> for OfferGrantInput {
    fn from(value: OfferAddOnGrantInput) -> Self {
        Self::AddOn(value)
    }
}

impl Serialize for OfferGrantInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Discount(value) => {
                codec::internally_tagged(serializer, "type", "discount", value)
            }
            Self::Credit(value) => codec::internally_tagged(serializer, "type", "credit", value),
            Self::Entitlement(value) => {
                codec::internally_tagged(serializer, "type", "entitlement", value)
            }
            Self::AddOn(value) => codec::internally_tagged(serializer, "type", "add_on", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for OfferGrantInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "discount" => Self::Discount(codec::from_value(value)?),
            "credit" => Self::Credit(codec::from_value(value)?),
            "entitlement" => Self::Entitlement(codec::from_value(value)?),
            "add_on" => Self::AddOn(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
