// this file is @generated
use super::{
    attributed_to::AttributedTo, metric_filter::MetricFilter,
    metric_segmentation_matrix::MetricSegmentationMatrix, unit_conversion::UnitConversion,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateMetricRequest {
    /// Absent = unchanged. Refused with 400 once a subscription for a resource prices the metric
    /// and is not terminated, or has an invoice that is not void, a draft included: create a new
    /// metric instead. Otherwise the customers' drafts are recomputed; finalized invoices stay.
    pub attributed_to: Option<Option<AttributedTo>>,

    pub description: Option<Option<String>>,

    /// Absent = leave filters untouched; present (even empty) = replace them.
    pub filters: Option<Option<Vec<MetricFilter>>>,

    pub name: Option<Option<String>>,

    pub segmentation_matrix: Option<Option<MetricSegmentationMatrix>>,

    pub unit_conversion: Option<Option<UnitConversion>>,

    /// What several units of the metric are called, e.g. `tokens`. See `unit_singular`.
    pub unit_plural: Option<Option<String>>,

    /// What one unit of the metric is called, e.g. `token`. Send `unit_singular` and
    /// `unit_plural` together; omit both to leave the label unchanged, or send both as empty
    /// strings to remove it. Trimmed; at most 32 characters.
    pub unit_singular: Option<Option<String>>,

    /// Omit to leave the breakdown key unchanged; send `null` to remove it.
    pub usage_breakdown_key: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateMetricRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            attributed_to: None,
            description: None,
            filters: None,
            name: None,
            segmentation_matrix: None,
            unit_conversion: None,
            unit_plural: None,
            unit_singular: None,
            usage_breakdown_key: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `attributed_to`.
    #[must_use]
    pub fn attributed_to(mut self, attributed_to: impl Into<AttributedTo>) -> Self {
        self.attributed_to = Some(Some(attributed_to.into()));
        self
    }

    /// Sends `attributed_to` as `null`, clearing it.
    #[must_use]
    pub fn clear_attributed_to(mut self) -> Self {
        self.attributed_to = Some(None);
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

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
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
}

impl crate::models::codec::Decode for UpdateMetricRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("attributed_to")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.nullable("filters")?;
        let field_3 = fields.nullable("name")?;
        let field_4 = fields.nullable("segmentation_matrix")?;
        let field_5 = fields.nullable("unit_conversion")?;
        let field_6 = fields.nullable("unit_plural")?;
        let field_7 = fields.nullable("unit_singular")?;
        let field_8 = fields.nullable("usage_breakdown_key")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributed_to: field_0,
            description: field_1,
            filters: field_2,
            name: field_3,
            segmentation_matrix: field_4,
            unit_conversion: field_5,
            unit_plural: field_6,
            unit_singular: field_7,
            usage_breakdown_key: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateMetricRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "attributed_to", &self.attributed_to)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "filters", &self.filters)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "segmentation_matrix", &self.segmentation_matrix)?;
        crate::models::codec::put_some(out, "unit_conversion", &self.unit_conversion)?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
        crate::models::codec::put_some(out, "usage_breakdown_key", &self.usage_breakdown_key)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateMetricRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateMetricRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
