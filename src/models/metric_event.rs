// this file is @generated
use super::{
    billable_metric_id::BillableMetricId,
    billing_metric_aggregate_enum::BillingMetricAggregateEnum, event_id::EventId,
    event_type::EventType, metric_segmentation_matrix::MetricSegmentationMatrix,
    product_family_id::ProductFamilyId, product_id::ProductId,
    unit_conversion_rounding_enum::UnitConversionRoundingEnum,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MetricEvent {
    pub aggregation_key: Option<String>,

    pub aggregation_type: BillingMetricAggregateEnum,

    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub metric_id: BillableMetricId,

    pub name: String,

    pub product_family_id: ProductFamilyId,

    pub product_id: Option<ProductId>,

    pub segmentation_matrix: Option<MetricSegmentationMatrix>,

    pub unit_conversion_factor: Option<i32>,

    pub unit_conversion_rounding: Option<UnitConversionRoundingEnum>,

    /// What several units of the metric are called, e.g. `tokens`.
    pub unit_plural: Option<String>,

    /// What one unit of the metric is called, e.g. `token`.
    pub unit_singular: Option<String>,

    pub usage_breakdown_key: Option<String>,

    pub usage_group_key: Option<String>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MetricEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        aggregation_type: impl Into<BillingMetricAggregateEnum>,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        metric_id: impl Into<BillableMetricId>,
        name: impl Into<String>,
        product_family_id: impl Into<ProductFamilyId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            aggregation_key: None,
            aggregation_type: aggregation_type.into(),
            code: code.into(),
            created_at,
            description: None,
            metric_id: metric_id.into(),
            name: name.into(),
            product_family_id: product_family_id.into(),
            product_id: None,
            segmentation_matrix: None,
            unit_conversion_factor: None,
            unit_conversion_rounding: None,
            unit_plural: None,
            unit_singular: None,
            usage_breakdown_key: None,
            usage_group_key: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MetricEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("aggregation_key")?;
        let field_1 = fields.required("aggregation_type")?;
        let field_2 = fields.required("code")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.optional("description")?;
        let field_5 = fields.required("metric_id")?;
        let field_6 = fields.required("name")?;
        let field_7 = fields.required("product_family_id")?;
        let field_8 = fields.optional("product_id")?;
        let field_9 = fields.optional("segmentation_matrix")?;
        let field_10 = fields.optional("unit_conversion_factor")?;
        let field_11 = fields.optional("unit_conversion_rounding")?;
        let field_12 = fields.optional("unit_plural")?;
        let field_13 = fields.optional("unit_singular")?;
        let field_14 = fields.optional("usage_breakdown_key")?;
        let field_15 = fields.optional("usage_group_key")?;
        let field_16 = fields.required("id")?;
        let field_17 = fields.required("timestamp")?;
        let field_18 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            aggregation_key: field_0,
            aggregation_type: field_1,
            code: field_2,
            created_at: field_3,
            description: field_4,
            metric_id: field_5,
            name: field_6,
            product_family_id: field_7,
            product_id: field_8,
            segmentation_matrix: field_9,
            unit_conversion_factor: field_10,
            unit_conversion_rounding: field_11,
            unit_plural: field_12,
            unit_singular: field_13,
            usage_breakdown_key: field_14,
            usage_group_key: field_15,
            id: field_16,
            timestamp: field_17,
            r#type: field_18,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MetricEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "aggregation_key", &self.aggregation_key)?;
        out.put("aggregation_type", &self.aggregation_type)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("metric_id", &self.metric_id)?;
        out.put("name", &self.name)?;
        out.put("product_family_id", &self.product_family_id)?;
        crate::models::codec::put_some(out, "product_id", &self.product_id)?;
        crate::models::codec::put_some(out, "segmentation_matrix", &self.segmentation_matrix)?;
        crate::models::codec::put_some(
            out,
            "unit_conversion_factor",
            &self.unit_conversion_factor,
        )?;
        crate::models::codec::put_some(
            out,
            "unit_conversion_rounding",
            &self.unit_conversion_rounding,
        )?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
        crate::models::codec::put_some(out, "usage_breakdown_key", &self.usage_breakdown_key)?;
        crate::models::codec::put_some(out, "usage_group_key", &self.usage_group_key)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MetricEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MetricEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
