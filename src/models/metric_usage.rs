// this file is @generated
use super::{
    billable_metric_id::BillableMetricId, grouped_usage::GroupedUsage, usage_cost::UsageCost,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MetricUsage {
    /// Beta: what the metric's usage adds so far to the subscription's next invoice, before
    /// discounts and credits, per currency or credit unit; empty while it bills nothing, as during
    /// a free trial or once cancelled.
    pub costs: Option<Vec<UsageCost>>,

    pub grouped_usage: Vec<GroupedUsage>,

    pub metric_code: String,

    pub metric_id: BillableMetricId,

    pub metric_name: String,

    pub total_value: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MetricUsage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        grouped_usage: Vec<GroupedUsage>,
        metric_code: impl Into<String>,
        metric_id: impl Into<BillableMetricId>,
        metric_name: impl Into<String>,
        total_value: rust_decimal::Decimal,
    ) -> Self {
        Self {
            costs: None,
            grouped_usage,
            metric_code: metric_code.into(),
            metric_id: metric_id.into(),
            metric_name: metric_name.into(),
            total_value,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MetricUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("costs")?;
        let field_1 = fields.required("grouped_usage")?;
        let field_2 = fields.required("metric_code")?;
        let field_3 = fields.required("metric_id")?;
        let field_4 = fields.required("metric_name")?;
        let field_5 = fields.required("total_value")?;
        let rest = fields.rest()?;
        Ok(Self {
            costs: field_0,
            grouped_usage: field_1,
            metric_code: field_2,
            metric_id: field_3,
            metric_name: field_4,
            total_value: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MetricUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "costs", &self.costs)?;
        out.put("grouped_usage", &self.grouped_usage)?;
        out.put("metric_code", &self.metric_code)?;
        out.put("metric_id", &self.metric_id)?;
        out.put("metric_name", &self.metric_name)?;
        out.put("total_value", &self.total_value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MetricUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MetricUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
