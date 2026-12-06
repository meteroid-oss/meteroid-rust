// this file is @generated
use super::{metric_ref::MetricRef, usage_amount::UsageAmount, usage_group::UsageGroup};

/// One metric's usage over the report's range.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MetricUsage {
    /// Beta, on a subscription's current period only: what the usage adds so far to its next
    /// invoice, before discounts and credits; empty while it bills nothing (a free trial).
    pub costs: Option<Vec<UsageAmount>>,

    /// The usage by the values of the metric's dimensions.
    pub groups: Vec<UsageGroup>,

    /// The metric.
    pub metric: MetricRef,

    /// The metric's name.
    pub name: String,

    /// Beta: what `costs` would reach at that pace, each usage window priced whole as its invoice
    /// prices it (tiers and volumes included). Usage priced in credit counts its credits: the
    /// money billed once the wallet runs out is not projected.
    pub projected_costs: Option<Vec<UsageAmount>>,

    /// Beta, on a subscription's current period only: `quantity` at its pace so far, at the
    /// period's end. Sums and counts grow linearly; max, latest, mean and unique counts stay as
    /// they are. Absent until an hour and 5% of every usage window have elapsed.
    pub projected_quantity: Option<rust_decimal::Decimal>,

    /// The usage, aggregated as the metric aggregates.
    pub quantity: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MetricUsage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        groups: Vec<UsageGroup>,
        metric: MetricRef,
        name: impl Into<String>,
        quantity: rust_decimal::Decimal,
    ) -> Self {
        Self {
            costs: None,
            groups,
            metric,
            name: name.into(),
            projected_costs: None,
            projected_quantity: None,
            quantity,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MetricUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("costs")?;
        let field_1 = fields.required("groups")?;
        let field_2 = fields.required("metric")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.optional("projected_costs")?;
        let field_5 = fields.optional("projected_quantity")?;
        let field_6 = fields.required("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            costs: field_0,
            groups: field_1,
            metric: field_2,
            name: field_3,
            projected_costs: field_4,
            projected_quantity: field_5,
            quantity: field_6,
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
        out.put("groups", &self.groups)?;
        out.put("metric", &self.metric)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "projected_costs", &self.projected_costs)?;
        crate::models::codec::put_some(out, "projected_quantity", &self.projected_quantity)?;
        out.put("quantity", &self.quantity)?;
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
