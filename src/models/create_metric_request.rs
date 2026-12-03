// this file is @generated
use super::{
    attributed_to::AttributedTo, billing_metric_aggregate_enum::BillingMetricAggregateEnum,
    metric_filter::MetricFilter, metric_segmentation_matrix::MetricSegmentationMatrix,
    product_family_id::ProductFamilyId, product_id::ProductId, unit_conversion::UnitConversion,
};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateMetricRequest {
    pub aggregation_key: Option<Option<String>>,

    pub aggregation_type: BillingMetricAggregateEnum,

    pub attributed_to: Option<AttributedTo>,

    pub code: String,

    pub description: Option<Option<String>>,

    /// Pre-aggregation property filters. Optional and backward-compatible; omit for none.
    pub filters: Option<Option<Vec<MetricFilter>>>,

    pub name: String,

    pub product_family_id: ProductFamilyId,

    pub product_id: Option<Option<ProductId>>,

    pub segmentation_matrix: Option<Option<MetricSegmentationMatrix>>,

    pub unit_conversion: Option<Option<UnitConversion>>,

    /// What several units of the metric are called, e.g. `tokens`. Set together with
    /// `unit_singular`. Trimmed; at most 32 characters.
    pub unit_plural: Option<Option<String>>,

    /// What one unit of the metric is called, e.g. `token`, used to label quantities and
    /// prices ("$12.00 per 1M tokens"). Set both `unit_singular` and `unit_plural`, or neither.
    /// Trimmed; at most 32 characters.
    pub unit_singular: Option<Option<String>>,

    /// Event property, e.g. `project_id`, that breaks each invoice line down by value. The line is
    /// still priced on its total usage, and each value shows its quantity and share of the amount.
    pub usage_breakdown_key: Option<Option<String>>,

    /// Event property, e.g. `cluster_id`, whose values are billed as separate invoice lines, each
    /// priced on its own usage.
    pub usage_group_key: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateMetricRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        aggregation_type: impl Into<BillingMetricAggregateEnum>,
        code: impl Into<String>,
        name: impl Into<String>,
        product_family_id: impl Into<ProductFamilyId>,
    ) -> Self {
        Self {
            aggregation_key: None,
            aggregation_type: aggregation_type.into(),
            attributed_to: None,
            code: code.into(),
            description: None,
            filters: None,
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

    /// Sets `aggregation_key`.
    #[must_use]
    pub fn aggregation_key(mut self, aggregation_key: impl Into<String>) -> Self {
        self.aggregation_key = Some(Some(aggregation_key.into()));
        self
    }

    /// Sends `aggregation_key` as `null`, clearing it.
    #[must_use]
    pub fn clear_aggregation_key(mut self) -> Self {
        self.aggregation_key = Some(None);
        self
    }

    /// Sets `attributed_to`.
    #[must_use]
    pub fn attributed_to(mut self, attributed_to: impl Into<AttributedTo>) -> Self {
        self.attributed_to = Some(attributed_to.into());
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `filters`.
    #[must_use]
    pub fn filters(mut self, filters: impl Into<Vec<MetricFilter>>) -> Self {
        self.filters = Some(Some(filters.into()));
        self
    }

    /// Sends `filters` as `null`, clearing it.
    #[must_use]
    pub fn clear_filters(mut self) -> Self {
        self.filters = Some(None);
        self
    }

    /// Sets `product_id`.
    #[must_use]
    pub fn product_id(mut self, product_id: impl Into<ProductId>) -> Self {
        self.product_id = Some(Some(product_id.into()));
        self
    }

    /// Sends `product_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_product_id(mut self) -> Self {
        self.product_id = Some(None);
        self
    }

    /// Sets `segmentation_matrix`.
    #[must_use]
    pub fn segmentation_matrix(
        mut self,
        segmentation_matrix: impl Into<MetricSegmentationMatrix>,
    ) -> Self {
        self.segmentation_matrix = Some(Some(segmentation_matrix.into()));
        self
    }

    /// Sends `segmentation_matrix` as `null`, clearing it.
    #[must_use]
    pub fn clear_segmentation_matrix(mut self) -> Self {
        self.segmentation_matrix = Some(None);
        self
    }

    /// Sets `unit_conversion`.
    #[must_use]
    pub fn unit_conversion(mut self, unit_conversion: impl Into<UnitConversion>) -> Self {
        self.unit_conversion = Some(Some(unit_conversion.into()));
        self
    }

    /// Sends `unit_conversion` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit_conversion(mut self) -> Self {
        self.unit_conversion = Some(None);
        self
    }

    /// Sets `unit_plural`.
    #[must_use]
    pub fn unit_plural(mut self, unit_plural: impl Into<String>) -> Self {
        self.unit_plural = Some(Some(unit_plural.into()));
        self
    }

    /// Sends `unit_plural` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit_plural(mut self) -> Self {
        self.unit_plural = Some(None);
        self
    }

    /// Sets `unit_singular`.
    #[must_use]
    pub fn unit_singular(mut self, unit_singular: impl Into<String>) -> Self {
        self.unit_singular = Some(Some(unit_singular.into()));
        self
    }

    /// Sends `unit_singular` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit_singular(mut self) -> Self {
        self.unit_singular = Some(None);
        self
    }

    /// Sets `usage_breakdown_key`.
    #[must_use]
    pub fn usage_breakdown_key(mut self, usage_breakdown_key: impl Into<String>) -> Self {
        self.usage_breakdown_key = Some(Some(usage_breakdown_key.into()));
        self
    }

    /// Sends `usage_breakdown_key` as `null`, clearing it.
    #[must_use]
    pub fn clear_usage_breakdown_key(mut self) -> Self {
        self.usage_breakdown_key = Some(None);
        self
    }

    /// Sets `usage_group_key`.
    #[must_use]
    pub fn usage_group_key(mut self, usage_group_key: impl Into<String>) -> Self {
        self.usage_group_key = Some(Some(usage_group_key.into()));
        self
    }

    /// Sends `usage_group_key` as `null`, clearing it.
    #[must_use]
    pub fn clear_usage_group_key(mut self) -> Self {
        self.usage_group_key = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateMetricRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("aggregation_key")?;
        let field_1 = fields.required("aggregation_type")?;
        let field_2 = fields.optional("attributed_to")?;
        let field_3 = fields.required("code")?;
        let field_4 = fields.nullable("description")?;
        let field_5 = fields.nullable("filters")?;
        let field_6 = fields.required("name")?;
        let field_7 = fields.required("product_family_id")?;
        let field_8 = fields.nullable("product_id")?;
        let field_9 = fields.nullable("segmentation_matrix")?;
        let field_10 = fields.nullable("unit_conversion")?;
        let field_11 = fields.nullable("unit_plural")?;
        let field_12 = fields.nullable("unit_singular")?;
        let field_13 = fields.nullable("usage_breakdown_key")?;
        let field_14 = fields.nullable("usage_group_key")?;
        let rest = fields.rest()?;
        Ok(Self {
            aggregation_key: field_0,
            aggregation_type: field_1,
            attributed_to: field_2,
            code: field_3,
            description: field_4,
            filters: field_5,
            name: field_6,
            product_family_id: field_7,
            product_id: field_8,
            segmentation_matrix: field_9,
            unit_conversion: field_10,
            unit_plural: field_11,
            unit_singular: field_12,
            usage_breakdown_key: field_13,
            usage_group_key: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateMetricRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "aggregation_key", &self.aggregation_key)?;
        out.put("aggregation_type", &self.aggregation_type)?;
        crate::models::codec::put_some(out, "attributed_to", &self.attributed_to)?;
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "filters", &self.filters)?;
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

impl serde::Serialize for CreateMetricRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateMetricRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
