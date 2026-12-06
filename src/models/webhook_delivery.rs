// this file is @generated
use super::{
    delivery_status::DeliveryStatus, event_id::EventId, webhook_delivery_id::WebhookDeliveryId,
    webhook_endpoint_id::WebhookEndpointId,
};

/// One event queued for one endpoint.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WebhookDelivery {
    /// Attempts made so far, the resends' included.
    pub attempts: i32,

    /// When it ended: succeeded, failed or cancelled.
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,

    /// When it was queued.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The endpoint it is sent to.
    pub endpoint: WebhookEndpointId,

    /// The event delivered: its payload's `id`.
    pub event: EventId,

    /// Its payload's `type`.
    pub event_type: String,

    /// The delivery's id, `whd_…`: the one `POST /webhooks/deliveries/{id}/resend` takes.
    pub id: WebhookDeliveryId,

    /// Why the last attempt failed, when it did.
    pub last_error: Option<String>,

    /// The HTTP status of the last answer.
    pub last_response_status: Option<i32>,

    /// Made by a resend or a test event.
    pub manual: bool,

    /// When the next attempt is due; absent once the delivery ended.
    pub next_attempt_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Where it is in its retry cycle.
    pub status: DeliveryStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WebhookDelivery {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        attempts: i32,
        created_at: chrono::DateTime<chrono::Utc>,
        endpoint: impl Into<WebhookEndpointId>,
        event: impl Into<EventId>,
        event_type: impl Into<String>,
        id: impl Into<WebhookDeliveryId>,
        manual: bool,
        status: impl Into<DeliveryStatus>,
    ) -> Self {
        Self {
            attempts,
            completed_at: None,
            created_at,
            endpoint: endpoint.into(),
            event: event.into(),
            event_type: event_type.into(),
            id: id.into(),
            last_error: None,
            last_response_status: None,
            manual,
            next_attempt_at: None,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WebhookDelivery {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("attempts")?;
        let field_1 = fields.optional("completed_at")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("endpoint")?;
        let field_4 = fields.required("event")?;
        let field_5 = fields.required("event_type")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.optional("last_error")?;
        let field_8 = fields.optional("last_response_status")?;
        let field_9 = fields.required("manual")?;
        let field_10 = fields.optional("next_attempt_at")?;
        let field_11 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            attempts: field_0,
            completed_at: field_1,
            created_at: field_2,
            endpoint: field_3,
            event: field_4,
            event_type: field_5,
            id: field_6,
            last_error: field_7,
            last_response_status: field_8,
            manual: field_9,
            next_attempt_at: field_10,
            status: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WebhookDelivery {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("attempts", &self.attempts)?;
        crate::models::codec::put_some(out, "completed_at", &self.completed_at)?;
        out.put("created_at", &self.created_at)?;
        out.put("endpoint", &self.endpoint)?;
        out.put("event", &self.event)?;
        out.put("event_type", &self.event_type)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "last_error", &self.last_error)?;
        crate::models::codec::put_some(out, "last_response_status", &self.last_response_status)?;
        out.put("manual", &self.manual)?;
        crate::models::codec::put_some(out, "next_attempt_at", &self.next_attempt_at)?;
        out.put("status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WebhookDelivery {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WebhookDelivery {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
