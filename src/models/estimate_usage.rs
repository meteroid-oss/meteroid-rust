// this file is @generated
use super::event_property_value::EventPropertyValue;

/// An event to price without ingesting it.
#[derive(Clone, Debug, PartialEq)]
pub struct EstimateUsage {
    /// The event code (`api_calls`): every metric of this code the subscription bills prices it.
    pub code: String,

    /// As ingested: what metrics filter, group and aggregate by.
    pub properties: Option<std::collections::HashMap<String, EventPropertyValue>>,

    /// RFC 3339, within the subscription's current period; now when left out.
    pub timestamp: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EstimateUsage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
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

impl crate::models::codec::Decode for EstimateUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.optional("properties")?;
        let field_2 = fields.nullable("timestamp")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            properties: field_1,
            timestamp: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EstimateUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "properties", &self.properties)?;
        crate::models::codec::put_some(out, "timestamp", &self.timestamp)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EstimateUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EstimateUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
