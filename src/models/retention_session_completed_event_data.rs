// this file is @generated
use super::{
    customer_ref::CustomerRef, retention_offer::RetentionOffer,
    retention_outcome::RetentionOutcome, retention_session_id::RetentionSessionId,
    subscription::Subscription,
};

/// A customer finished the portal cancel flow: kept by an offer, asking to be contacted, or
/// cancelled.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionSessionCompletedEventData {
    pub comment: Option<String>,

    pub completed_at: chrono::DateTime<chrono::Utc>,

    pub customer: CustomerRef,

    /// When the accepted offer or the cancellation takes effect.
    pub effective_date: Option<chrono::NaiveDate>,

    pub outcome: RetentionOutcome,

    /// The reason the customer picked.
    pub reason: Option<String>,

    /// The cancel flow's offer accepted, or the one declined before cancelling.
    pub retention_offer: Option<RetentionOffer>,

    /// The cancel flow's session.
    pub session: RetentionSessionId,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionSessionCompletedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        completed_at: chrono::DateTime<chrono::Utc>,
        customer: CustomerRef,
        outcome: impl Into<RetentionOutcome>,
        session: impl Into<RetentionSessionId>,
        subscription: Subscription,
    ) -> Self {
        Self {
            comment: None,
            completed_at,
            customer,
            effective_date: None,
            outcome: outcome.into(),
            reason: None,
            retention_offer: None,
            session: session.into(),
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionSessionCompletedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("comment")?;
        let field_1 = fields.required("completed_at")?;
        let field_2 = fields.required("customer")?;
        let field_3 = fields.optional("effective_date")?;
        let field_4 = fields.required("outcome")?;
        let field_5 = fields.optional("reason")?;
        let field_6 = fields.optional("retention_offer")?;
        let field_7 = fields.required("session")?;
        let field_8 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            comment: field_0,
            completed_at: field_1,
            customer: field_2,
            effective_date: field_3,
            outcome: field_4,
            reason: field_5,
            retention_offer: field_6,
            session: field_7,
            subscription: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionSessionCompletedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "comment", &self.comment)?;
        out.put("completed_at", &self.completed_at)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "effective_date", &self.effective_date)?;
        out.put("outcome", &self.outcome)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "retention_offer", &self.retention_offer)?;
        out.put("session", &self.session)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionSessionCompletedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionSessionCompletedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
