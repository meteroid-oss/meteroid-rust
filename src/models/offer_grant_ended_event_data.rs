// this file is @generated
use super::{
    customer_ref::CustomerRef, offer_grant_end_reason::OfferGrantEndReason, offer_ref::OfferRef,
    subscription::Subscription, subscription_grant::SubscriptionGrant,
};

/// A grant of an offer applied to a subscription ended: its window over, its subscription
/// ended or never started, or ended early on request.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferGrantEndedEventData {
    pub customer: CustomerRef,

    /// When it ended.
    pub ended_at: chrono::DateTime<chrono::Utc>,

    /// The grant, as the subscription's `grants` read it.
    pub grant: SubscriptionGrant,

    /// The offer that gave it.
    pub offer: OfferRef,

    pub reason: OfferGrantEndReason,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferGrantEndedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        ended_at: chrono::DateTime<chrono::Utc>,
        grant: impl Into<SubscriptionGrant>,
        offer: OfferRef,
        reason: impl Into<OfferGrantEndReason>,
        subscription: Subscription,
    ) -> Self {
        Self {
            customer,
            ended_at,
            grant: grant.into(),
            offer,
            reason: reason.into(),
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferGrantEndedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("ended_at")?;
        let field_2 = fields.required("grant")?;
        let field_3 = fields.required("offer")?;
        let field_4 = fields.required("reason")?;
        let field_5 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            ended_at: field_1,
            grant: field_2,
            offer: field_3,
            reason: field_4,
            subscription: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferGrantEndedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("ended_at", &self.ended_at)?;
        out.put("grant", &self.grant)?;
        out.put("offer", &self.offer)?;
        out.put("reason", &self.reason)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferGrantEndedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferGrantEndedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
