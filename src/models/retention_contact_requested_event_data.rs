// this file is @generated
use super::{
    customer_ref::CustomerRef, money::Money, retention_offer::RetentionOffer,
    retention_session_id::RetentionSessionId, subscription::Subscription,
};

/// A customer in the portal cancel flow asked to be contacted instead of cancelling: the
/// subscription is kept.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionContactRequestedEventData {
    pub comment: Option<String>,

    pub customer: CustomerRef,

    /// The subscription's monthly recurring revenue when the contact was requested.
    pub mrr: Money,

    /// The reason the customer picked.
    pub reason: Option<String>,

    pub requested_at: chrono::DateTime<chrono::Utc>,

    /// The contact offer the customer took, as shown.
    pub retention_offer: RetentionOffer,

    /// The cancel flow's session.
    pub session: RetentionSessionId,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionContactRequestedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        mrr: Money,
        requested_at: chrono::DateTime<chrono::Utc>,
        retention_offer: RetentionOffer,
        session: impl Into<RetentionSessionId>,
        subscription: Subscription,
    ) -> Self {
        Self {
            comment: None,
            customer,
            mrr,
            reason: None,
            requested_at,
            retention_offer,
            session: session.into(),
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionContactRequestedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("comment")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("mrr")?;
        let field_3 = fields.optional("reason")?;
        let field_4 = fields.required("requested_at")?;
        let field_5 = fields.required("retention_offer")?;
        let field_6 = fields.required("session")?;
        let field_7 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            comment: field_0,
            customer: field_1,
            mrr: field_2,
            reason: field_3,
            requested_at: field_4,
            retention_offer: field_5,
            session: field_6,
            subscription: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionContactRequestedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "comment", &self.comment)?;
        out.put("customer", &self.customer)?;
        out.put("mrr", &self.mrr)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("requested_at", &self.requested_at)?;
        out.put("retention_offer", &self.retention_offer)?;
        out.put("session", &self.session)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionContactRequestedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionContactRequestedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
