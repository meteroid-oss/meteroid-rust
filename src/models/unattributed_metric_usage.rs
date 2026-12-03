// this file is @generated
use super::billable_metric_id::BillableMetricId;

/// A metric's usage over `[from, until)` that no subscription bills: only subscriptions for
/// resources price the metric, and the usage is attributed to none of their resources.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UnattributedMetricUsage {
    pub from: chrono::DateTime<chrono::Utc>,

    pub metric_code: String,

    pub metric_id: BillableMetricId,

    pub metric_name: String,

    pub total_value: rust_decimal::Decimal,

    pub until: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UnattributedMetricUsage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        from: chrono::DateTime<chrono::Utc>,
        metric_code: impl Into<String>,
        metric_id: impl Into<BillableMetricId>,
        metric_name: impl Into<String>,
        total_value: rust_decimal::Decimal,
        until: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            from,
            metric_code: metric_code.into(),
            metric_id: metric_id.into(),
            metric_name: metric_name.into(),
            total_value,
            until,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UnattributedMetricUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("from")?;
        let field_1 = fields.required("metric_code")?;
        let field_2 = fields.required("metric_id")?;
        let field_3 = fields.required("metric_name")?;
        let field_4 = fields.required("total_value")?;
        let field_5 = fields.required("until")?;
        let rest = fields.rest()?;
        Ok(Self {
            from: field_0,
            metric_code: field_1,
            metric_id: field_2,
            metric_name: field_3,
            total_value: field_4,
            until: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UnattributedMetricUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("from", &self.from)?;
        out.put("metric_code", &self.metric_code)?;
        out.put("metric_id", &self.metric_id)?;
        out.put("metric_name", &self.metric_name)?;
        out.put("total_value", &self.total_value)?;
        out.put("until", &self.until)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UnattributedMetricUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UnattributedMetricUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
