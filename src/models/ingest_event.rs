// this file is @generated
use super::event_property_value::EventPropertyValue;

/// One usage event.
#[derive(Clone, Debug, PartialEq)]
pub struct IngestEvent {
    /// The event code (`api_calls`): every metric of this `event_code` reads the event.
    pub code: String,

    /// The customer: its Meteroid id, or its external id.
    pub customer: String,

    /// 1 to 255 characters; a UUID or ULID is recommended. An event is deduplicated by its
    /// `event_id` and `customer`: the first copy received is kept, later copies are ignored.
    pub event_id: String,

    /// What metrics filter, group and aggregate by.
    pub properties: Option<std::collections::HashMap<String, EventPropertyValue>>,

    /// RFC 3339; the time it is received when left out. Between 24 hours ago and 1 hour from
    /// now, or up to 13 months ago with `allow_backfilling`.
    pub timestamp: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IngestEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        customer: impl Into<String>,
        event_id: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            customer: customer.into(),
            event_id: event_id.into(),
            properties: None,
            timestamp: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `properties`.
    #[must_use]
    pub fn properties(
        mut self,
        properties: impl Into<std::collections::HashMap<String, EventPropertyValue>>,
    ) -> Self {
        self.properties = Some(properties.into());
        self
    }

    /// Sets `timestamp`.
    #[must_use]
    pub fn timestamp(mut self, timestamp: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.timestamp = Some(Some(timestamp.into()));
        self
    }

    /// Sends `timestamp` as `null`, clearing it.
    #[must_use]
    pub fn clear_timestamp(mut self) -> Self {
        self.timestamp = Some(None);
        self
    }
}

impl crate::models::codec::Decode for IngestEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("event_id")?;
        let field_3 = fields.optional("properties")?;
        let field_4 = fields.nullable("timestamp")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            customer: field_1,
            event_id: field_2,
            properties: field_3,
            timestamp: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IngestEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("customer", &self.customer)?;
        out.put("event_id", &self.event_id)?;
        crate::models::codec::put_some(out, "properties", &self.properties)?;
        crate::models::codec::put_some(out, "timestamp", &self.timestamp)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IngestEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IngestEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
