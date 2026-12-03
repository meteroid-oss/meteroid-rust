// this file is @generated
use super::{pending_scheduled_event::PendingScheduledEvent, subscription::Subscription};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CancelSubscriptionResponse {
    /// Changes still scheduled after this request, including the cancellation.
    pub pending_events: Vec<PendingScheduledEvent>,

    /// Date the subscription ends at the start of: its first day without service. Empty when the
    /// cancellation applied immediately.
    pub scheduled_cancellation_date: Option<chrono::NaiveDate>,

    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancelSubscriptionResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(pending_events: Vec<PendingScheduledEvent>, subscription: Subscription) -> Self {
        Self {
            pending_events,
            scheduled_cancellation_date: None,
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancelSubscriptionResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("pending_events")?;
        let field_1 = fields.optional("scheduled_cancellation_date")?;
        let field_2 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            pending_events: field_0,
            scheduled_cancellation_date: field_1,
            subscription: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancelSubscriptionResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("pending_events", &self.pending_events)?;
        crate::models::codec::put_some(
            out,
            "scheduled_cancellation_date",
            &self.scheduled_cancellation_date,
        )?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancelSubscriptionResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancelSubscriptionResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
