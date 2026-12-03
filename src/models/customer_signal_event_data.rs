// this file is @generated
use super::customer_id::CustomerId;

/// A customer's built-in signal raised, escalated or resolved.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerSignalEventData {
    /// expansion, risk, contracts or billing.
    pub category: String,

    /// The built-in signal, e.g. `payment_failing` or `usage_collapse`.
    pub code: String,

    pub customer_id: CustomerId,

    pub customer_name: Option<String>,

    /// What the signal measured, by signal.
    pub evidence: Option<std::collections::HashMap<String, serde_json::Value>>,

    pub fired_at: chrono::DateTime<chrono::Utc>,

    /// The revenue at stake, signed, in `impact_currency`'s minor units.
    pub impact_cents: Option<i64>,

    pub impact_currency: Option<String>,

    pub name: String,

    /// When it was raised, escalated or resolved.
    pub occurred_at: chrono::DateTime<chrono::Utc>,

    /// The highest severity the signal reached.
    pub peak_severity: Option<String>,

    /// info, warning or critical.
    pub severity: String,

    /// The signal: one per customer and window, raised then resolved.
    pub signal_id: String,

    pub window_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerSignalEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        category: impl Into<String>,
        code: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        fired_at: chrono::DateTime<chrono::Utc>,
        name: impl Into<String>,
        occurred_at: chrono::DateTime<chrono::Utc>,
        severity: impl Into<String>,
        signal_id: impl Into<String>,
        window_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            category: category.into(),
            code: code.into(),
            customer_id: customer_id.into(),
            customer_name: None,
            evidence: None,
            fired_at,
            impact_cents: None,
            impact_currency: None,
            name: name.into(),
            occurred_at,
            peak_severity: None,
            severity: severity.into(),
            signal_id: signal_id.into(),
            window_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerSignalEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("category")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("customer_id")?;
        let field_3 = fields.optional("customer_name")?;
        let field_4 = fields.optional("evidence")?;
        let field_5 = fields.required("fired_at")?;
        let field_6 = fields.optional("impact_cents")?;
        let field_7 = fields.optional("impact_currency")?;
        let field_8 = fields.required("name")?;
        let field_9 = fields.required("occurred_at")?;
        let field_10 = fields.optional("peak_severity")?;
        let field_11 = fields.required("severity")?;
        let field_12 = fields.required("signal_id")?;
        let field_13 = fields.required("window_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            category: field_0,
            code: field_1,
            customer_id: field_2,
            customer_name: field_3,
            evidence: field_4,
            fired_at: field_5,
            impact_cents: field_6,
            impact_currency: field_7,
            name: field_8,
            occurred_at: field_9,
            peak_severity: field_10,
            severity: field_11,
            signal_id: field_12,
            window_date: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerSignalEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("category", &self.category)?;
        out.put("code", &self.code)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "customer_name", &self.customer_name)?;
        crate::models::codec::put_some(out, "evidence", &self.evidence)?;
        out.put("fired_at", &self.fired_at)?;
        crate::models::codec::put_some(out, "impact_cents", &self.impact_cents)?;
        crate::models::codec::put_some(out, "impact_currency", &self.impact_currency)?;
        out.put("name", &self.name)?;
        out.put("occurred_at", &self.occurred_at)?;
        crate::models::codec::put_some(out, "peak_severity", &self.peak_severity)?;
        out.put("severity", &self.severity)?;
        out.put("signal_id", &self.signal_id)?;
        out.put("window_date", &self.window_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerSignalEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerSignalEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
