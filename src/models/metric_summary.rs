// this file is @generated
use super::{
    attributed_to::AttributedTo, billable_metric_id::BillableMetricId,
    billing_metric_aggregate_enum::BillingMetricAggregateEnum,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MetricSummary {
    pub aggregation_key: Option<String>,

    pub aggregation_type: BillingMetricAggregateEnum,

    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    pub attributed_to: AttributedTo,

    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub id: BillableMetricId,

    pub name: String,

    /// What several units of the metric are called, e.g. `tokens`.
    pub unit_plural: Option<String>,

    /// What one unit of the metric is called, e.g. `token`.
    pub unit_singular: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MetricSummary {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        aggregation_type: impl Into<BillingMetricAggregateEnum>,
        attributed_to: impl Into<AttributedTo>,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<BillableMetricId>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            aggregation_key: None,
            aggregation_type: aggregation_type.into(),
            archived_at: None,
            attributed_to: attributed_to.into(),
            code: code.into(),
            created_at,
            description: None,
            id: id.into(),
            name: name.into(),
            unit_plural: None,
            unit_singular: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MetricSummary {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("aggregation_key")?;
        let field_1 = fields.required("aggregation_type")?;
        let field_2 = fields.optional("archived_at")?;
        let field_3 = fields.required("attributed_to")?;
        let field_4 = fields.required("code")?;
        let field_5 = fields.required("created_at")?;
        let field_6 = fields.optional("description")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("name")?;
        let field_9 = fields.optional("unit_plural")?;
        let field_10 = fields.optional("unit_singular")?;
        let rest = fields.rest()?;
        Ok(Self {
            aggregation_key: field_0,
            aggregation_type: field_1,
            archived_at: field_2,
            attributed_to: field_3,
            code: field_4,
            created_at: field_5,
            description: field_6,
            id: field_7,
            name: field_8,
            unit_plural: field_9,
            unit_singular: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MetricSummary {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "aggregation_key", &self.aggregation_key)?;
        out.put("aggregation_type", &self.aggregation_type)?;
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("attributed_to", &self.attributed_to)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MetricSummary {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MetricSummary {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
