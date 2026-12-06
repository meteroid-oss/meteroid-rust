// this file is @generated
use super::event_property_value::EventPropertyValue;

/// The event to amend, by its customer, and what replaces its timestamp and properties.
#[derive(Clone, Debug, PartialEq)]
pub struct AmendEvent {
    /// Accept a timestamp up to 13 months in the past, not 24 hours. `false` by default.
    pub allow_backfilling: Option<bool>,

    /// The event's customer: its Meteroid id or its external id.
    pub customer: String,

    /// The corrected properties, as an ingested event's: they replace the stored ones.
    pub properties: std::collections::HashMap<String, EventPropertyValue>,

    /// RFC 3339. Between 24 hours ago and 1 hour from now, or up to 13 months ago with
    /// `allow_backfilling`.
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AmendEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: impl Into<String>,
        properties: std::collections::HashMap<String, EventPropertyValue>,
        timestamp: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            allow_backfilling: None,
            customer: customer.into(),
            properties,
            timestamp,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `allow_backfilling`.
    #[must_use]
    pub fn allow_backfilling(mut self, allow_backfilling: impl Into<bool>) -> Self {
        self.allow_backfilling = Some(allow_backfilling.into());
        self
    }
}

impl crate::models::codec::Decode for AmendEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("allow_backfilling")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("properties")?;
        let field_3 = fields.required("timestamp")?;
        let rest = fields.rest()?;
        Ok(Self {
            allow_backfilling: field_0,
            customer: field_1,
            properties: field_2,
            timestamp: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AmendEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "allow_backfilling", &self.allow_backfilling)?;
        out.put("customer", &self.customer)?;
        out.put("properties", &self.properties)?;
        out.put("timestamp", &self.timestamp)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AmendEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AmendEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
