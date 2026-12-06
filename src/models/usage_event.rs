// this file is @generated
use super::event_cost::EventCost;

/// A usage event a metric read, as metering keeps it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageEvent {
    /// Per-unit prices and rates by dimension only: absent for prices depending on the whole
    /// period's usage, and for a metric whose unit conversion rounds.
    pub cost: Option<EventCost>,

    /// The id the event was ingested with.
    pub id: String,

    /// Its properties, each value as text.
    pub properties: std::collections::HashMap<String, String>,

    /// The billed units it adds; absent when the aggregation cannot be split per event, or the
    /// event does not count.
    pub quantity: Option<rust_decimal::Decimal>,

    /// When it happened: the `timestamp` it was ingested with.
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        properties: std::collections::HashMap<String, String>,
        timestamp: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            cost: None,
            id: id.into(),
            properties,
            quantity: None,
            timestamp,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("cost")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.required("properties")?;
        let field_3 = fields.optional("quantity")?;
        let field_4 = fields.required("timestamp")?;
        let rest = fields.rest()?;
        Ok(Self {
            cost: field_0,
            id: field_1,
            properties: field_2,
            quantity: field_3,
            timestamp: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        out.put("id", &self.id)?;
        out.put("properties", &self.properties)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        out.put("timestamp", &self.timestamp)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
