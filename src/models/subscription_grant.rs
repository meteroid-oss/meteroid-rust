// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    subscription_add_on_grant::SubscriptionAddOnGrant,
    subscription_credit_grant::SubscriptionCreditGrant,
    subscription_discount_grant::SubscriptionDiscountGrant,
    subscription_entitlement_grant::SubscriptionEntitlementGrant,
};
use crate::models::codec;

/// A grant of an offer applied to the subscription: what it gives (as its offer's grant), its
/// dates there, where it came from and the row it wrote.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SubscriptionGrant {
    Discount(SubscriptionDiscountGrant),
    Credit(SubscriptionCreditGrant),
    Entitlement(SubscriptionEntitlementGrant),
    AddOn(SubscriptionAddOnGrant),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl SubscriptionGrant {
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

impl From<SubscriptionDiscountGrant> for SubscriptionGrant {
    fn from(value: SubscriptionDiscountGrant) -> Self {
        Self::Discount(value)
    }
}

impl From<SubscriptionCreditGrant> for SubscriptionGrant {
    fn from(value: SubscriptionCreditGrant) -> Self {
        Self::Credit(value)
    }
}

impl From<SubscriptionEntitlementGrant> for SubscriptionGrant {
    fn from(value: SubscriptionEntitlementGrant) -> Self {
        Self::Entitlement(value)
    }
}

impl From<SubscriptionAddOnGrant> for SubscriptionGrant {
    fn from(value: SubscriptionAddOnGrant) -> Self {
        Self::AddOn(value)
    }
}

impl Serialize for SubscriptionGrant {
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

impl<'de> Deserialize<'de> for SubscriptionGrant {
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
