// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    offer_add_on_grant::OfferAddOnGrant, offer_credit_grant::OfferCreditGrant,
    offer_discount_grant::OfferDiscountGrant, offer_entitlement_grant::OfferEntitlementGrant,
};
use crate::models::codec;

/// What an offer gives, for a window: a `discount`, promotional `credit`, an `entitlement` or an
/// `add_on`.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum OfferGrant {
    Discount(OfferDiscountGrant),
    Credit(OfferCreditGrant),
    Entitlement(OfferEntitlementGrant),
    AddOn(OfferAddOnGrant),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl OfferGrant {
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

impl From<OfferDiscountGrant> for OfferGrant {
    fn from(value: OfferDiscountGrant) -> Self {
        Self::Discount(value)
    }
}

impl From<OfferCreditGrant> for OfferGrant {
    fn from(value: OfferCreditGrant) -> Self {
        Self::Credit(value)
    }
}

impl From<OfferEntitlementGrant> for OfferGrant {
    fn from(value: OfferEntitlementGrant) -> Self {
        Self::Entitlement(value)
    }
}

impl From<OfferAddOnGrant> for OfferGrant {
    fn from(value: OfferAddOnGrant) -> Self {
        Self::AddOn(value)
    }
}

impl Serialize for OfferGrant {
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

impl<'de> Deserialize<'de> for OfferGrant {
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
