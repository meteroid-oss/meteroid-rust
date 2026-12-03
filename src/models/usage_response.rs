// this file is @generated
use super::{metric_usage::MetricUsage, usage_cost::UsageCost};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageResponse {
    /// Beta: when `totals` and the metrics' `costs` were computed. These are present only when a
    /// subscription's current billing period is read (no `start_date` nor `end_date`) and its
    /// usage could be priced.
    pub computed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub period_end: chrono::NaiveDate,

    pub period_start: chrono::NaiveDate,

    /// Beta: the sum of the metrics' `costs`, per currency or credit unit.
    pub totals: Option<Vec<UsageCost>>,

    pub usage: Vec<MetricUsage>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        period_end: chrono::NaiveDate,
        period_start: chrono::NaiveDate,
        usage: Vec<MetricUsage>,
    ) -> Self {
        Self {
            computed_at: None,
            period_end,
            period_start,
            totals: None,
            usage,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("computed_at")?;
        let field_1 = fields.required("period_end")?;
        let field_2 = fields.required("period_start")?;
        let field_3 = fields.optional("totals")?;
        let field_4 = fields.required("usage")?;
        let rest = fields.rest()?;
        Ok(Self {
            computed_at: field_0,
            period_end: field_1,
            period_start: field_2,
            totals: field_3,
            usage: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "computed_at", &self.computed_at)?;
        out.put("period_end", &self.period_end)?;
        out.put("period_start", &self.period_start)?;
        crate::models::codec::put_some(out, "totals", &self.totals)?;
        out.put("usage", &self.usage)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
