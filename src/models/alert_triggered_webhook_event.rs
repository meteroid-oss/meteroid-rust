// this file is @generated
use super::{alert_id::AlertId, customer_id::CustomerId, event_id::EventId, event_type::EventType};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AlertTriggeredWebhookEvent {
    pub alert_id: AlertId,

    /// The customers a signal flagged, at most 100.
    pub customer_ids: Vec<CustomerId>,

    /// `monitor` (a metric crossing its condition) or `signal` (customers entering a segment).
    pub kind: String,

    pub metric_key: String,

    pub name: String,

    /// `INFO`, `WARNING` or `CRITICAL`.
    pub severity: String,

    pub summary: String,

    pub triggered_at: chrono::DateTime<chrono::Utc>,

    /// The monitor's value; absent for a signal.
    pub value: Option<f64>,

    pub window_date: chrono::NaiveDate,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AlertTriggeredWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        alert_id: impl Into<AlertId>,
        customer_ids: Vec<CustomerId>,
        kind: impl Into<String>,
        metric_key: impl Into<String>,
        name: impl Into<String>,
        severity: impl Into<String>,
        summary: impl Into<String>,
        triggered_at: chrono::DateTime<chrono::Utc>,
        window_date: chrono::NaiveDate,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            alert_id: alert_id.into(),
            customer_ids,
            kind: kind.into(),
            metric_key: metric_key.into(),
            name: name.into(),
            severity: severity.into(),
            summary: summary.into(),
            triggered_at,
            value: None,
            window_date,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AlertTriggeredWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("alert_id")?;
        let field_1 = fields.required("customer_ids")?;
        let field_2 = fields.required("kind")?;
        let field_3 = fields.required("metric_key")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.required("severity")?;
        let field_6 = fields.required("summary")?;
        let field_7 = fields.required("triggered_at")?;
        let field_8 = fields.optional("value")?;
        let field_9 = fields.required("window_date")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.required("timestamp")?;
        let field_12 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            alert_id: field_0,
            customer_ids: field_1,
            kind: field_2,
            metric_key: field_3,
            name: field_4,
            severity: field_5,
            summary: field_6,
            triggered_at: field_7,
            value: field_8,
            window_date: field_9,
            id: field_10,
            timestamp: field_11,
            r#type: field_12,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AlertTriggeredWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("alert_id", &self.alert_id)?;
        out.put("customer_ids", &self.customer_ids)?;
        out.put("kind", &self.kind)?;
        out.put("metric_key", &self.metric_key)?;
        out.put("name", &self.name)?;
        out.put("severity", &self.severity)?;
        out.put("summary", &self.summary)?;
        out.put("triggered_at", &self.triggered_at)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        out.put("window_date", &self.window_date)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AlertTriggeredWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AlertTriggeredWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
