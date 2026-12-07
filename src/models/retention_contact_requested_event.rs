// this file is @generated
use super::{
    event_id::EventId, retention_contact_requested_event_data::RetentionContactRequestedEventData,
};

/// The payload of `retention.contact_requested` in API v2's shape, sent to an endpoint whose `api_version` is `2026-12-04` or later; `data` is a `RetentionContactRequestedEventData`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionContactRequestedEvent {
    /// The version the payload is rendered at: the endpoint's `api_version` when the event was processed.
    pub api_version: String,

    /// When the event was recorded.
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub data: RetentionContactRequestedEventData,

    /// The event's id, also its `webhook-id` header: the same on every retry and to every endpoint.
    pub id: EventId,

    /// The event type, which tells the payloads of `WebhookEvent` apart.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionContactRequestedEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        api_version: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        data: RetentionContactRequestedEventData,
        id: impl Into<EventId>,
    ) -> Self {
        Self {
            api_version: api_version.into(),
            created_at,
            data,
            id: id.into(),
            r#type: "retention.contact_requested".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionContactRequestedEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("api_version")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("data")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            api_version: field_0,
            created_at: field_1,
            data: field_2,
            id: field_3,
            r#type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionContactRequestedEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("api_version", &self.api_version)?;
        out.put("created_at", &self.created_at)?;
        out.put("data", &self.data)?;
        out.put("id", &self.id)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionContactRequestedEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionContactRequestedEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
