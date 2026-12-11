// this file is @generated
use super::{
    aggregation::Aggregation, amounts_in::AmountsIn, attributed_to::AttributedTo,
    billable_metric_id::BillableMetricId, filter::Filter, metric_measure::MetricMeasure,
    product_family_ref::ProductFamilyRef, product_ref::ProductRef, unit_conversion::UnitConversion,
};

/// What usage is measured by: the usage events carrying `event_code`, filtered, then aggregated
/// per period.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Metric {
    pub aggregation: Aggregation,

    /// The event property aggregated, for all but a count.
    pub aggregation_key: Option<String>,

    /// For a metric of money only.
    pub amounts_in: Option<AmountsIn>,

    /// Archived: off the catalog for new uses; what already names it keeps billing.
    pub archived: bool,

    /// Whose subscriptions bill its events.
    pub attributed_to: AttributedTo,

    /// The event property each invoice line is broken down by, still priced on its total.
    pub breakdown_by: Option<String>,

    /// Unique per tenant, immutable: what paths and references name the metric by.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    /// The code the usage events it reads carry; several metrics may read one.
    pub event_code: String,

    pub family: ProductFamilyRef,

    /// Only the events matching every one count; empty counts them all.
    pub filters: Vec<Filter>,

    /// The event property whose values are billed as lines of their own, each priced alone.
    pub group_by: Option<String>,

    pub id: BillableMetricId,

    pub measures: MetricMeasure,

    pub name: String,

    /// The product it measures.
    pub product: Option<ProductRef>,

    /// How usage is scaled before it is priced; absent when it is priced as aggregated.
    pub unit_conversion: Option<UnitConversion>,

    /// What several units are called (`tokens`); absent without a unit.
    pub unit_plural: Option<String>,

    /// What one unit is called (`token`); absent without a unit.
    pub unit_singular: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Metric {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        aggregation: impl Into<Aggregation>,
        archived: bool,
        attributed_to: impl Into<AttributedTo>,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        event_code: impl Into<String>,
        family: ProductFamilyRef,
        filters: Vec<Filter>,
        id: impl Into<BillableMetricId>,
        measures: impl Into<MetricMeasure>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            aggregation: aggregation.into(),
            aggregation_key: None,
            amounts_in: None,
            archived,
            attributed_to: attributed_to.into(),
            breakdown_by: None,
            code: code.into(),
            created_at,
            description: None,
            event_code: event_code.into(),
            family,
            filters,
            group_by: None,
            id: id.into(),
            measures: measures.into(),
            name: name.into(),
            product: None,
            unit_conversion: None,
            unit_plural: None,
            unit_singular: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Metric {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("aggregation")?;
        let field_1 = fields.optional("aggregation_key")?;
        let field_2 = fields.optional("amounts_in")?;
        let field_3 = fields.required("archived")?;
        let field_4 = fields.required("attributed_to")?;
        let field_5 = fields.optional("breakdown_by")?;
        let field_6 = fields.required("code")?;
        let field_7 = fields.required("created_at")?;
        let field_8 = fields.optional("description")?;
        let field_9 = fields.required("event_code")?;
        let field_10 = fields.required("family")?;
        let field_11 = fields.required("filters")?;
        let field_12 = fields.optional("group_by")?;
        let field_13 = fields.required("id")?;
        let field_14 = fields.required("measures")?;
        let field_15 = fields.required("name")?;
        let field_16 = fields.optional("product")?;
        let field_17 = fields.optional("unit_conversion")?;
        let field_18 = fields.optional("unit_plural")?;
        let field_19 = fields.optional("unit_singular")?;
        let rest = fields.rest()?;
        Ok(Self {
            aggregation: field_0,
            aggregation_key: field_1,
            amounts_in: field_2,
            archived: field_3,
            attributed_to: field_4,
            breakdown_by: field_5,
            code: field_6,
            created_at: field_7,
            description: field_8,
            event_code: field_9,
            family: field_10,
            filters: field_11,
            group_by: field_12,
            id: field_13,
            measures: field_14,
            name: field_15,
            product: field_16,
            unit_conversion: field_17,
            unit_plural: field_18,
            unit_singular: field_19,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Metric {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("aggregation", &self.aggregation)?;
        crate::models::codec::put_some(out, "aggregation_key", &self.aggregation_key)?;
        crate::models::codec::put_some(out, "amounts_in", &self.amounts_in)?;
        out.put("archived", &self.archived)?;
        out.put("attributed_to", &self.attributed_to)?;
        crate::models::codec::put_some(out, "breakdown_by", &self.breakdown_by)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("event_code", &self.event_code)?;
        out.put("family", &self.family)?;
        out.put("filters", &self.filters)?;
        crate::models::codec::put_some(out, "group_by", &self.group_by)?;
        out.put("id", &self.id)?;
        out.put("measures", &self.measures)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::put_some(out, "unit_conversion", &self.unit_conversion)?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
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
