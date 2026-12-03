// this file is @generated
use super::{
    customer_id::CustomerId, event_id::EventId, event_type::EventType,
    subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TrialEndingWebhookEvent {
    /// When billing starts, the trial converting at its end; absent when its end cancels the
    /// subscription or waits for a decision.
    pub billing_starts_on: Option<chrono::NaiveDate>,

    pub customer_id: CustomerId,

    /// Whether the trial billed nothing: always for a trial started now.
    pub free: bool,

    /// Whether the subscription has a payment method it is charged or invoiced with.
    pub has_payment_method: Option<bool>,

    pub subscription_id: SubscriptionId,

    /// The trial's end, exclusive.
    pub trial_end: chrono::NaiveDate,

    /// The trial offer it was redeemed from.
    pub trial_offer_id: Option<String>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TrialEndingWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer_id: impl Into<CustomerId>,
        free: bool,
        subscription_id: impl Into<SubscriptionId>,
        trial_end: chrono::NaiveDate,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            billing_starts_on: None,
            customer_id: customer_id.into(),
            free,
            has_payment_method: None,
            subscription_id: subscription_id.into(),
            trial_end,
            trial_offer_id: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TrialEndingWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("billing_starts_on")?;
        let field_1 = fields.required("customer_id")?;
        let field_2 = fields.required("free")?;
        let field_3 = fields.optional("has_payment_method")?;
        let field_4 = fields.required("subscription_id")?;
        let field_5 = fields.required("trial_end")?;
        let field_6 = fields.optional("trial_offer_id")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("timestamp")?;
        let field_9 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_starts_on: field_0,
            customer_id: field_1,
            free: field_2,
            has_payment_method: field_3,
            subscription_id: field_4,
            trial_end: field_5,
            trial_offer_id: field_6,
            id: field_7,
            timestamp: field_8,
            r#type: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TrialEndingWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "billing_starts_on", &self.billing_starts_on)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("free", &self.free)?;
        crate::models::codec::put_some(out, "has_payment_method", &self.has_payment_method)?;
        out.put("subscription_id", &self.subscription_id)?;
        out.put("trial_end", &self.trial_end)?;
        crate::models::codec::put_some(out, "trial_offer_id", &self.trial_offer_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TrialEndingWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TrialEndingWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
