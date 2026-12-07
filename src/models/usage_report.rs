// this file is @generated
use super::{metric_usage::MetricUsage, usage_amount::UsageAmount};

/// Usage by metric over `[from, to)`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageReport {
    /// On a subscription's current period only: when the reading, quantities included, was
    /// computed; it is shared for up to 30 seconds.
    pub computed_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The start, inclusive.
    pub from: chrono::DateTime<chrono::Utc>,

    /// The usage of each metric.
    pub metrics: Vec<MetricUsage>,

    /// Beta: the metrics' projected costs added up; absent unless every metric has one.
    pub projected_totals: Option<Vec<UsageAmount>>,

    /// The end, exclusive.
    pub to: chrono::DateTime<chrono::Utc>,

    /// Beta: the metrics' costs added up, per currency or credit unit.
    pub totals: Option<Vec<UsageAmount>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageReport {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        from: chrono::DateTime<chrono::Utc>,
        metrics: Vec<MetricUsage>,
        to: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            computed_at: None,
            from,
            metrics,
            projected_totals: None,
            to,
            totals: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageReport {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("computed_at")?;
        let field_1 = fields.required("from")?;
        let field_2 = fields.required("metrics")?;
        let field_3 = fields.optional("projected_totals")?;
        let field_4 = fields.required("to")?;
        let field_5 = fields.optional("totals")?;
        let rest = fields.rest()?;
        Ok(Self {
            computed_at: field_0,
            from: field_1,
            metrics: field_2,
            projected_totals: field_3,
            to: field_4,
            totals: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageReport {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "computed_at", &self.computed_at)?;
        out.put("from", &self.from)?;
        out.put("metrics", &self.metrics)?;
        crate::models::codec::put_some(out, "projected_totals", &self.projected_totals)?;
        out.put("to", &self.to)?;
        crate::models::codec::put_some(out, "totals", &self.totals)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageReport {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageReport {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
