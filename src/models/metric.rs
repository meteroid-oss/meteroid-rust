// this file is @generated
use super::{
    attributed_to::AttributedTo, billable_metric_id::BillableMetricId,
    billing_metric_aggregate_enum::BillingMetricAggregateEnum, metric_filter::MetricFilter,
    metric_segmentation_matrix::MetricSegmentationMatrix, product_family_id::ProductFamilyId,
    product_id::ProductId, unit_conversion::UnitConversion,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Metric {
    pub aggregation_key: Option<String>,

    pub aggregation_type: BillingMetricAggregateEnum,

    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    pub attributed_to: AttributedTo,

    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub filters: Option<Vec<MetricFilter>>,

    pub id: BillableMetricId,

    pub name: String,

    pub product_family_id: ProductFamilyId,

    pub product_id: Option<ProductId>,

    pub segmentation_matrix: Option<MetricSegmentationMatrix>,

    pub unit_conversion: Option<UnitConversion>,

    /// What several units of the metric are called, e.g. `tokens`.
    pub unit_plural: Option<String>,

    /// What one unit of the metric is called, e.g. `token`. Set together with `unit_plural`.
    pub unit_singular: Option<String>,

    /// Event property, e.g. `project_id`, that breaks each invoice line down by value. The line is
    /// still priced on its total usage, and each value shows its quantity and share of the amount.
    pub usage_breakdown_key: Option<String>,

    /// Event property, e.g. `cluster_id`, whose values are billed as separate invoice lines, each
    /// priced on its own usage.
    pub usage_group_key: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Metric {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        aggregation_type: impl Into<BillingMetricAggregateEnum>,
        attributed_to: impl Into<AttributedTo>,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<BillableMetricId>,
        name: impl Into<String>,
        product_family_id: impl Into<ProductFamilyId>,
    ) -> Self {
        Self {
            aggregation_key: None,
            aggregation_type: aggregation_type.into(),
            archived_at: None,
            attributed_to: attributed_to.into(),
            code: code.into(),
            created_at,
            description: None,
            filters: None,
            id: id.into(),
            name: name.into(),
            product_family_id: product_family_id.into(),
            product_id: None,
            segmentation_matrix: None,
            unit_conversion: None,
            unit_plural: None,
            unit_singular: None,
            usage_breakdown_key: None,
            usage_group_key: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Metric {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("aggregation_key")?;
        let field_1 = fields.required("aggregation_type")?;
        let field_2 = fields.optional("archived_at")?;
        let field_3 = fields.required("attributed_to")?;
        let field_4 = fields.required("code")?;
        let field_5 = fields.required("created_at")?;
        let field_6 = fields.optional("description")?;
        let field_7 = fields.optional("filters")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("name")?;
        let field_10 = fields.required("product_family_id")?;
        let field_11 = fields.optional("product_id")?;
        let field_12 = fields.optional("segmentation_matrix")?;
        let field_13 = fields.optional("unit_conversion")?;
        let field_14 = fields.optional("unit_plural")?;
        let field_15 = fields.optional("unit_singular")?;
        let field_16 = fields.optional("usage_breakdown_key")?;
        let field_17 = fields.optional("usage_group_key")?;
        let rest = fields.rest()?;
        Ok(Self {
            aggregation_key: field_0,
            aggregation_type: field_1,
            archived_at: field_2,
            attributed_to: field_3,
            code: field_4,
            created_at: field_5,
            description: field_6,
            filters: field_7,
            id: field_8,
            name: field_9,
            product_family_id: field_10,
            product_id: field_11,
            segmentation_matrix: field_12,
            unit_conversion: field_13,
            unit_plural: field_14,
            unit_singular: field_15,
            usage_breakdown_key: field_16,
            usage_group_key: field_17,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Metric {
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
        crate::models::codec::put_some(out, "filters", &self.filters)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("product_family_id", &self.product_family_id)?;
        crate::models::codec::put_some(out, "product_id", &self.product_id)?;
        crate::models::codec::put_some(out, "segmentation_matrix", &self.segmentation_matrix)?;
        crate::models::codec::put_some(out, "unit_conversion", &self.unit_conversion)?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
        crate::models::codec::put_some(out, "usage_breakdown_key", &self.usage_breakdown_key)?;
        crate::models::codec::put_some(out, "usage_group_key", &self.usage_group_key)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Metric {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Metric {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
