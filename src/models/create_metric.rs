// this file is @generated
use super::{
    aggregation::Aggregation, amounts_in::AmountsIn, attributed_to::AttributedTo, filter::Filter,
    metric_measure::MetricMeasure, unit_conversion::UnitConversion,
};

/// A metric to create.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateMetric {
    /// Immutable.
    pub aggregation: Aggregation,

    /// The event property aggregated; required but for a count.
    pub aggregation_key: Option<Option<String>>,

    /// For a metric of money only: `whole_units` when left out. A metric of money takes no
    /// `unit_conversion`.
    pub amounts_in: Option<Option<AmountsIn>>,

    /// The customer's own subscriptions when left out.
    pub attributed_to: Option<Option<AttributedTo>>,

    /// The event property each invoice line is broken down by, still priced on its total; refused
    /// (`403`) when usage breakdowns are not in the organization's plan.
    pub breakdown_by: Option<Option<String>>,

    /// Unique per tenant, immutable; the event code, made unique (`-2`, `-3`…), when left out.
    pub code: Option<Option<String>>,

    pub description: Option<Option<String>>,

    /// The code the usage events it reads carry, immutable; `code` when left out. Several metrics
    /// may read one. One of `code` and `event_code` is sent at least.
    pub event_code: Option<Option<String>>,

    /// The product family, by code or id; the default family when left out.
    pub family: Option<Option<String>>,

    /// Only the events matching every one count; all of them when empty.
    pub filters: Option<Vec<Filter>>,

    /// The event property whose values are billed as lines of their own, each priced alone.
    /// Immutable.
    pub group_by: Option<Option<String>>,

    /// `quantity` when left out.
    pub measures: Option<Option<MetricMeasure>>,

    pub name: String,

    /// The product it measures, by code or id.
    pub product: Option<Option<String>>,

    /// Usage divided by a factor and rounded before it is priced; none by default.
    pub unit_conversion: Option<Option<UnitConversion>>,

    /// What several units are called (`tokens`); sent with `unit_singular`.
    pub unit_plural: Option<Option<String>>,

    /// What one unit is called (`token`); sent with `unit_plural`.
    pub unit_singular: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateMetric {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(aggregation: impl Into<Aggregation>, name: impl Into<String>) -> Self {
        Self {
            aggregation: aggregation.into(),
            aggregation_key: None,
            amounts_in: None,
            attributed_to: None,
            breakdown_by: None,
            code: None,
            description: None,
            event_code: None,
            family: None,
            filters: None,
            group_by: None,
            measures: None,
            name: name.into(),
            product: None,
            unit_conversion: None,
            unit_plural: None,
            unit_singular: None,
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

    /// Sets `amounts_in`.
    #[must_use]
    pub fn amounts_in(mut self, amounts_in: impl Into<AmountsIn>) -> Self {
        self.amounts_in = Some(Some(amounts_in.into()));
        self
    }

    /// Sends `amounts_in` as `null`, clearing it.
    #[must_use]
    pub fn clear_amounts_in(mut self) -> Self {
        self.amounts_in = Some(None);
        self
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

    /// Sets `breakdown_by`.
    #[must_use]
    pub fn breakdown_by(mut self, breakdown_by: impl Into<String>) -> Self {
        self.breakdown_by = Some(Some(breakdown_by.into()));
        self
    }

    /// Sends `breakdown_by` as `null`, clearing it.
    #[must_use]
    pub fn clear_breakdown_by(mut self) -> Self {
        self.breakdown_by = Some(None);
        self
    }

    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(Some(code.into()));
        self
    }

    /// Sends `code` as `null`, clearing it.
    #[must_use]
    pub fn clear_code(mut self) -> Self {
        self.code = Some(None);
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

    /// Sets `event_code`.
    #[must_use]
    pub fn event_code(mut self, event_code: impl Into<String>) -> Self {
        self.event_code = Some(Some(event_code.into()));
        self
    }

    /// Sends `event_code` as `null`, clearing it.
    #[must_use]
    pub fn clear_event_code(mut self) -> Self {
        self.event_code = Some(None);
        self
    }

    /// Sets `family`.
    #[must_use]
    pub fn family(mut self, family: impl Into<String>) -> Self {
        self.family = Some(Some(family.into()));
        self
    }

    /// Sends `family` as `null`, clearing it.
    #[must_use]
    pub fn clear_family(mut self) -> Self {
        self.family = Some(None);
        self
    }

    /// Sets `filters`.
    #[must_use]
    pub fn filters(mut self, filters: impl Into<Vec<Filter>>) -> Self {
        self.filters = Some(filters.into());
        self
    }

    /// Sets `group_by`.
    #[must_use]
    pub fn group_by(mut self, group_by: impl Into<String>) -> Self {
        self.group_by = Some(Some(group_by.into()));
        self
    }

    /// Sends `group_by` as `null`, clearing it.
    #[must_use]
    pub fn clear_group_by(mut self) -> Self {
        self.group_by = Some(None);
        self
    }

    /// Sets `measures`.
    #[must_use]
    pub fn measures(mut self, measures: impl Into<MetricMeasure>) -> Self {
        self.measures = Some(Some(measures.into()));
        self
    }

    /// Sends `measures` as `null`, clearing it.
    #[must_use]
    pub fn clear_measures(mut self) -> Self {
        self.measures = Some(None);
        self
    }

    /// Sets `product`.
    #[must_use]
    pub fn product(mut self, product: impl Into<String>) -> Self {
        self.product = Some(Some(product.into()));
        self
    }

    /// Sends `product` as `null`, clearing it.
    #[must_use]
    pub fn clear_product(mut self) -> Self {
        self.product = Some(None);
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
}

impl crate::models::codec::Decode for CreateMetric {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("aggregation")?;
        let field_1 = fields.nullable("aggregation_key")?;
        let field_2 = fields.nullable("amounts_in")?;
        let field_3 = fields.nullable("attributed_to")?;
        let field_4 = fields.nullable("breakdown_by")?;
        let field_5 = fields.nullable("code")?;
        let field_6 = fields.nullable("description")?;
        let field_7 = fields.nullable("event_code")?;
        let field_8 = fields.nullable("family")?;
        let field_9 = fields.optional("filters")?;
        let field_10 = fields.nullable("group_by")?;
        let field_11 = fields.nullable("measures")?;
        let field_12 = fields.required("name")?;
        let field_13 = fields.nullable("product")?;
        let field_14 = fields.nullable("unit_conversion")?;
        let field_15 = fields.nullable("unit_plural")?;
        let field_16 = fields.nullable("unit_singular")?;
        let rest = fields.rest()?;
        Ok(Self {
            aggregation: field_0,
            aggregation_key: field_1,
            amounts_in: field_2,
            attributed_to: field_3,
            breakdown_by: field_4,
            code: field_5,
            description: field_6,
            event_code: field_7,
            family: field_8,
            filters: field_9,
            group_by: field_10,
            measures: field_11,
            name: field_12,
            product: field_13,
            unit_conversion: field_14,
            unit_plural: field_15,
            unit_singular: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateMetric {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("aggregation", &self.aggregation)?;
        crate::models::codec::put_some(out, "aggregation_key", &self.aggregation_key)?;
        crate::models::codec::put_some(out, "amounts_in", &self.amounts_in)?;
        crate::models::codec::put_some(out, "attributed_to", &self.attributed_to)?;
        crate::models::codec::put_some(out, "breakdown_by", &self.breakdown_by)?;
        crate::models::codec::put_some(out, "code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "event_code", &self.event_code)?;
        crate::models::codec::put_some(out, "family", &self.family)?;
        crate::models::codec::put_some(out, "filters", &self.filters)?;
        crate::models::codec::put_some(out, "group_by", &self.group_by)?;
        crate::models::codec::put_some(out, "measures", &self.measures)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::put_some(out, "unit_conversion", &self.unit_conversion)?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateMetric {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateMetric {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
