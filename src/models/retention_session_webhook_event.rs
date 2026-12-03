// this file is @generated
use super::{
    customer_id::CustomerId, event_id::EventId, event_type::EventType,
    retention_offer_kind::RetentionOfferKind, retention_outcome::RetentionOutcome,
    retention_session_id::RetentionSessionId, subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionSessionWebhookEvent {
    pub comment: Option<String>,

    pub completed_at: chrono::DateTime<chrono::Utc>,

    pub customer_id: CustomerId,

    /// When the accepted offer or the cancellation takes effect.
    pub effective_date: Option<chrono::NaiveDate>,

    /// The offer accepted, or the one declined before cancelling.
    pub offer_kind: Option<RetentionOfferKind>,

    pub offer_title: Option<String>,

    pub outcome: RetentionOutcome,

    /// The reason the customer picked.
    pub reason: Option<String>,

    pub session_id: RetentionSessionId,

    pub subscription_id: SubscriptionId,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionSessionWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        completed_at: chrono::DateTime<chrono::Utc>,
        customer_id: impl Into<CustomerId>,
        outcome: impl Into<RetentionOutcome>,
        session_id: impl Into<RetentionSessionId>,
        subscription_id: impl Into<SubscriptionId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            comment: None,
            completed_at,
            customer_id: customer_id.into(),
            effective_date: None,
            offer_kind: None,
            offer_title: None,
            outcome: outcome.into(),
            reason: None,
            session_id: session_id.into(),
            subscription_id: subscription_id.into(),
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionSessionWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("comment")?;
        let field_1 = fields.required("completed_at")?;
        let field_2 = fields.required("customer_id")?;
        let field_3 = fields.optional("effective_date")?;
        let field_4 = fields.optional("offer_kind")?;
        let field_5 = fields.optional("offer_title")?;
        let field_6 = fields.required("outcome")?;
        let field_7 = fields.optional("reason")?;
        let field_8 = fields.required("session_id")?;
        let field_9 = fields.required("subscription_id")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.required("timestamp")?;
        let field_12 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            comment: field_0,
            completed_at: field_1,
            customer_id: field_2,
            effective_date: field_3,
            offer_kind: field_4,
            offer_title: field_5,
            outcome: field_6,
            reason: field_7,
            session_id: field_8,
            subscription_id: field_9,
            id: field_10,
            timestamp: field_11,
            r#type: field_12,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionSessionWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "comment", &self.comment)?;
        out.put("completed_at", &self.completed_at)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "effective_date", &self.effective_date)?;
        crate::models::codec::put_some(out, "offer_kind", &self.offer_kind)?;
        crate::models::codec::put_some(out, "offer_title", &self.offer_title)?;
        out.put("outcome", &self.outcome)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("session_id", &self.session_id)?;
        out.put("subscription_id", &self.subscription_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionSessionWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionSessionWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
