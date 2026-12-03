// this file is @generated
use super::{
    coupon_id::CouponId, customer_id::CustomerId, event_id::EventId, event_type::EventType,
    offer_application_source::OfferApplicationSource, offer_grant_id::OfferGrantId,
    offer_id::OfferId, subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferAppliedWebhookEvent {
    pub applied_at: chrono::DateTime<chrono::Utc>,

    /// The coupon whose code gave it.
    pub coupon_id: Option<CouponId>,

    pub customer_id: CustomerId,

    /// The grants it gives.
    pub grant_ids: Vec<OfferGrantId>,

    pub offer_id: OfferId,

    /// Absent for a source this version does not know.
    pub source: Option<OfferApplicationSource>,

    pub subscription_id: SubscriptionId,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferAppliedWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applied_at: chrono::DateTime<chrono::Utc>,
        customer_id: impl Into<CustomerId>,
        grant_ids: Vec<OfferGrantId>,
        offer_id: impl Into<OfferId>,
        subscription_id: impl Into<SubscriptionId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            applied_at,
            coupon_id: None,
            customer_id: customer_id.into(),
            grant_ids,
            offer_id: offer_id.into(),
            source: None,
            subscription_id: subscription_id.into(),
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferAppliedWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applied_at")?;
        let field_1 = fields.optional("coupon_id")?;
        let field_2 = fields.required("customer_id")?;
        let field_3 = fields.required("grant_ids")?;
        let field_4 = fields.required("offer_id")?;
        let field_5 = fields.optional("source")?;
        let field_6 = fields.required("subscription_id")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("timestamp")?;
        let field_9 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied_at: field_0,
            coupon_id: field_1,
            customer_id: field_2,
            grant_ids: field_3,
            offer_id: field_4,
            source: field_5,
            subscription_id: field_6,
            id: field_7,
            timestamp: field_8,
            r#type: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferAppliedWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applied_at", &self.applied_at)?;
        crate::models::codec::put_some(out, "coupon_id", &self.coupon_id)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("grant_ids", &self.grant_ids)?;
        out.put("offer_id", &self.offer_id)?;
        crate::models::codec::put_some(out, "source", &self.source)?;
        out.put("subscription_id", &self.subscription_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferAppliedWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferAppliedWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
