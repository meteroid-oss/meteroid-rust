// this file is @generated
use super::{
    customer_id::CustomerId, event_id::EventId, event_type::EventType,
    offer_grant_end_reason::OfferGrantEndReason, offer_grant_id::OfferGrantId,
    offer_grant_type::OfferGrantType, offer_id::OfferId, subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferGrantEndedWebhookEvent {
    pub customer_id: CustomerId,

    pub ended_at: chrono::DateTime<chrono::Utc>,

    pub grant_id: OfferGrantId,

    /// What it gave; absent for a kind this version does not know.
    pub kind: Option<OfferGrantType>,

    pub offer_id: OfferId,

    pub reason: OfferGrantEndReason,

    pub subscription_id: SubscriptionId,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferGrantEndedWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer_id: impl Into<CustomerId>,
        ended_at: chrono::DateTime<chrono::Utc>,
        grant_id: impl Into<OfferGrantId>,
        offer_id: impl Into<OfferId>,
        reason: impl Into<OfferGrantEndReason>,
        subscription_id: impl Into<SubscriptionId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            customer_id: customer_id.into(),
            ended_at,
            grant_id: grant_id.into(),
            kind: None,
            offer_id: offer_id.into(),
            reason: reason.into(),
            subscription_id: subscription_id.into(),
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferGrantEndedWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer_id")?;
        let field_1 = fields.required("ended_at")?;
        let field_2 = fields.required("grant_id")?;
        let field_3 = fields.optional("kind")?;
        let field_4 = fields.required("offer_id")?;
        let field_5 = fields.required("reason")?;
        let field_6 = fields.required("subscription_id")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("timestamp")?;
        let field_9 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer_id: field_0,
            ended_at: field_1,
            grant_id: field_2,
            kind: field_3,
            offer_id: field_4,
            reason: field_5,
            subscription_id: field_6,
            id: field_7,
            timestamp: field_8,
            r#type: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferGrantEndedWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer_id", &self.customer_id)?;
        out.put("ended_at", &self.ended_at)?;
        out.put("grant_id", &self.grant_id)?;
        crate::models::codec::put_some(out, "kind", &self.kind)?;
        out.put("offer_id", &self.offer_id)?;
        out.put("reason", &self.reason)?;
        out.put("subscription_id", &self.subscription_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferGrantEndedWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferGrantEndedWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
