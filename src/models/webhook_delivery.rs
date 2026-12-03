// this file is @generated
use super::{
    event_id::EventId, webhook_delivery_id::WebhookDeliveryId,
    webhook_delivery_status::WebhookDeliveryStatus, webhook_endpoint_id::WebhookEndpointId,
};

/// One event queued for one endpoint, with the state of its retry cycle.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WebhookDelivery {
    pub attempt_count: i32,

    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub endpoint_id: WebhookEndpointId,

    pub event_type: String,

    pub id: WebhookDeliveryId,

    pub last_error: Option<String>,

    pub last_response_status: Option<i32>,

    /// True when the delivery was created by a resend or a test event.
    pub manual: bool,

    pub message_id: EventId,

    pub next_attempt_at: Option<chrono::DateTime<chrono::Utc>>,

    pub status: WebhookDeliveryStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WebhookDelivery {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        attempt_count: i32,
        created_at: chrono::DateTime<chrono::Utc>,
        endpoint_id: impl Into<WebhookEndpointId>,
        event_type: impl Into<String>,
        id: impl Into<WebhookDeliveryId>,
        manual: bool,
        message_id: impl Into<EventId>,
        status: impl Into<WebhookDeliveryStatus>,
    ) -> Self {
        Self {
            attempt_count,
            completed_at: None,
            created_at,
            endpoint_id: endpoint_id.into(),
            event_type: event_type.into(),
            id: id.into(),
            last_error: None,
            last_response_status: None,
            manual,
            message_id: message_id.into(),
            next_attempt_at: None,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WebhookDelivery {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("attempt_count")?;
        let field_1 = fields.optional("completed_at")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("endpoint_id")?;
        let field_4 = fields.required("event_type")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.optional("last_error")?;
        let field_7 = fields.optional("last_response_status")?;
        let field_8 = fields.required("manual")?;
        let field_9 = fields.required("message_id")?;
        let field_10 = fields.optional("next_attempt_at")?;
        let field_11 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            attempt_count: field_0,
            completed_at: field_1,
            created_at: field_2,
            endpoint_id: field_3,
            event_type: field_4,
            id: field_5,
            last_error: field_6,
            last_response_status: field_7,
            manual: field_8,
            message_id: field_9,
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
        out.put("attempt_count", &self.attempt_count)?;
        crate::models::codec::put_some(out, "completed_at", &self.completed_at)?;
        out.put("created_at", &self.created_at)?;
        out.put("endpoint_id", &self.endpoint_id)?;
        out.put("event_type", &self.event_type)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "last_error", &self.last_error)?;
        crate::models::codec::put_some(out, "last_response_status", &self.last_response_status)?;
        out.put("manual", &self.manual)?;
        out.put("message_id", &self.message_id)?;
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
