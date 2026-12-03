// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    /// Billable metric code. Max 512 characters.
    pub code: String,

    /// Meteroid customer ID or external customer alias.
    pub customer_id: String,

    /// Unique event identifier. Max 255 characters. A UUID or ULID is recommended.
    pub event_id: String,

    /// Arbitrary string key-value pairs used by billable metrics for filtering and aggregation.
    pub properties: Option<std::collections::HashMap<String, String>>,

    /// RFC 3339 timestamp. Defaults to ingestion time if omitted.
    /// Must be between 24 hours ago and 1 hour from now. Set `allow_backfilling` to accept timestamps up to 13 months in the past.
    pub timestamp: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Event {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        customer_id: impl Into<String>,
        event_id: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            customer_id: customer_id.into(),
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
        properties: impl Into<std::collections::HashMap<String, String>>,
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

impl crate::models::codec::Decode for Event {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("customer_id")?;
        let field_2 = fields.required("event_id")?;
        let field_3 = fields.optional("properties")?;
        let field_4 = fields.nullable("timestamp")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            customer_id: field_1,
            event_id: field_2,
            properties: field_3,
            timestamp: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Event {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("event_id", &self.event_id)?;
        crate::models::codec::put_some(out, "properties", &self.properties)?;
        crate::models::codec::put_some(out, "timestamp", &self.timestamp)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Event {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Event {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
