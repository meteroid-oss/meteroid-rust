// this file is @generated
use super::{
    customer_id::CustomerId, retention_session_id::RetentionSessionId,
    subscription_id::SubscriptionId,
};

/// A customer took the cancel flow's contact offer: the subscription is kept, your team is to
/// reach out.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionContactRequestEventData {
    pub comment: Option<String>,

    pub currency: String,

    pub customer_id: CustomerId,

    /// The subscription's MRR when the contact was requested, in minor units of `currency`.
    pub mrr_cents: i64,

    /// The contact offer's title, as the customer was shown it.
    pub offer_title: Option<String>,

    /// The reason the customer picked.
    pub reason: Option<String>,

    pub requested_at: chrono::DateTime<chrono::Utc>,

    pub session_id: RetentionSessionId,

    pub subscription_id: SubscriptionId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionContactRequestEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        mrr_cents: i64,
        requested_at: chrono::DateTime<chrono::Utc>,
        session_id: impl Into<RetentionSessionId>,
        subscription_id: impl Into<SubscriptionId>,
    ) -> Self {
        Self {
            comment: None,
            currency: currency.into(),
            customer_id: customer_id.into(),
            mrr_cents,
            offer_title: None,
            reason: None,
            requested_at,
            session_id: session_id.into(),
            subscription_id: subscription_id.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionContactRequestEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("comment")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("customer_id")?;
        let field_3 = fields.required("mrr_cents")?;
        let field_4 = fields.optional("offer_title")?;
        let field_5 = fields.optional("reason")?;
        let field_6 = fields.required("requested_at")?;
        let field_7 = fields.required("session_id")?;
        let field_8 = fields.required("subscription_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            comment: field_0,
            currency: field_1,
            customer_id: field_2,
            mrr_cents: field_3,
            offer_title: field_4,
            reason: field_5,
            requested_at: field_6,
            session_id: field_7,
            subscription_id: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionContactRequestEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "comment", &self.comment)?;
        out.put("currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("mrr_cents", &self.mrr_cents)?;
        crate::models::codec::put_some(out, "offer_title", &self.offer_title)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("requested_at", &self.requested_at)?;
        out.put("session_id", &self.session_id)?;
        out.put("subscription_id", &self.subscription_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionContactRequestEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionContactRequestEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
