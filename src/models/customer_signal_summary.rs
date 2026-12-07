// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerSignalSummary {
    /// expansion, risk, contracts or billing.
    pub category: String,

    /// The built-in signal, e.g. `payment_failing` or `usage_collapse`.
    pub code: String,

    /// What it measured, by signal.
    pub evidence: Option<std::collections::HashMap<String, serde_json::Value>>,

    pub fired_at: chrono::DateTime<chrono::Utc>,

    /// One per customer and window, raised then resolved.
    pub id: String,

    /// The revenue at stake, signed, in `impact_currency`'s minor units.
    pub impact: Option<i64>,

    pub impact_currency: Option<String>,

    pub name: String,

    /// When it was raised, escalated or resolved.
    pub occurred_at: chrono::DateTime<chrono::Utc>,

    /// The highest severity it reached.
    pub peak_severity: Option<String>,

    /// info, warning or critical.
    pub severity: String,

    pub window_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerSignalSummary {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        category: impl Into<String>,
        code: impl Into<String>,
        fired_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<String>,
        name: impl Into<String>,
        occurred_at: chrono::DateTime<chrono::Utc>,
        severity: impl Into<String>,
        window_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            category: category.into(),
            code: code.into(),
            evidence: None,
            fired_at,
            id: id.into(),
            impact: None,
            impact_currency: None,
            name: name.into(),
            occurred_at,
            peak_severity: None,
            severity: severity.into(),
            window_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerSignalSummary {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("category")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.optional("evidence")?;
        let field_3 = fields.required("fired_at")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.optional("impact")?;
        let field_6 = fields.optional("impact_currency")?;
        let field_7 = fields.required("name")?;
        let field_8 = fields.required("occurred_at")?;
        let field_9 = fields.optional("peak_severity")?;
        let field_10 = fields.required("severity")?;
        let field_11 = fields.required("window_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            category: field_0,
            code: field_1,
            evidence: field_2,
            fired_at: field_3,
            id: field_4,
            impact: field_5,
            impact_currency: field_6,
            name: field_7,
            occurred_at: field_8,
            peak_severity: field_9,
            severity: field_10,
            window_date: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerSignalSummary {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("category", &self.category)?;
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "evidence", &self.evidence)?;
        out.put("fired_at", &self.fired_at)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "impact", &self.impact)?;
        crate::models::codec::put_some(out, "impact_currency", &self.impact_currency)?;
        out.put("name", &self.name)?;
        out.put("occurred_at", &self.occurred_at)?;
        crate::models::codec::put_some(out, "peak_severity", &self.peak_severity)?;
        out.put("severity", &self.severity)?;
        out.put("window_date", &self.window_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerSignalSummary {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerSignalSummary {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
