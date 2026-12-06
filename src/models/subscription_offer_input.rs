// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{named_offer::NamedOffer, no_offer::NoOffer, offer_of_the_plan::OfferOfThePlan};
use crate::models::codec;

/// What a new subscription is given beside its plan: the plan's start offer, none, or a catalog
/// offer. Left out: the plan's start offer, nothing when the customer already had it. Its trial
/// is the offer's unless `trial` asks none or its own.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SubscriptionOfferInput {
    Plan(OfferOfThePlan),
    None(NoOffer),
    Offer(NamedOffer),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl SubscriptionOfferInput {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Plan(_) => Some("plan"),
            Self::None(_) => Some("none"),
            Self::Offer(_) => Some("offer"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<OfferOfThePlan> for SubscriptionOfferInput {
    fn from(value: OfferOfThePlan) -> Self {
        Self::Plan(value)
    }
}

impl From<NoOffer> for SubscriptionOfferInput {
    fn from(value: NoOffer) -> Self {
        Self::None(value)
    }
}

impl From<NamedOffer> for SubscriptionOfferInput {
    fn from(value: NamedOffer) -> Self {
        Self::Offer(value)
    }
}

impl Serialize for SubscriptionOfferInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Plan(value) => codec::internally_tagged(serializer, "type", "plan", value),
            Self::None(value) => codec::internally_tagged(serializer, "type", "none", value),
            Self::Offer(value) => codec::internally_tagged(serializer, "type", "offer", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for SubscriptionOfferInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "plan" => Self::Plan(codec::from_value(value)?),
            "none" => Self::None(codec::from_value(value)?),
            "offer" => Self::Offer(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
