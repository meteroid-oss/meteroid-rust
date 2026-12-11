// this file is @generated
use super::{
    amounts_in::AmountsIn, attributed_to::AttributedTo, filter::Filter,
    metric_measure::MetricMeasure, unit_conversion::UnitConversion,
};

/// A merge patch. The code, event code, aggregation, group, family and product never change.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateMetric {
    /// For a metric of money only; sent alone, the metric stays one of money.
    pub amounts_in: Option<Option<AmountsIn>>,

    /// Applies to the periods not yet finalized: their draft invoices are recomputed. Fixed
    /// once a subscription for a resource has invoiced the metric, refused while one is live.
    pub attributed_to: Option<Option<AttributedTo>>,

    /// The event property each invoice line is broken down by; `null` removes it. Refused
    /// (`403`) when usage breakdowns are not in the organization's plan.
    pub breakdown_by: Option<Option<String>>,

    pub description: Option<Option<String>>,

    /// Replaces every filter; `[]` removes them.
    pub filters: Option<Option<Vec<Filter>>>,

    /// Applies to the periods not yet finalized, as `unit_conversion` does.
    pub measures: Option<Option<MetricMeasure>>,

    pub name: Option<Option<String>>,

    /// `null` removes it: usage is then priced as aggregated.
    pub unit_conversion: Option<Option<UnitConversion>>,

    /// Sent with `unit_singular`.
    pub unit_plural: Option<Option<String>>,

    /// Sent with `unit_plural`; both `null` remove the unit.
    pub unit_singular: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateMetric {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            amounts_in: None,
            attributed_to: None,
            breakdown_by: None,
            description: None,
            filters: None,
            measures: None,
            name: None,
            unit_conversion: None,
            unit_plural: None,
            unit_singular: None,
            extra: serde_json::Map::new(),
        }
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
    pub fn filters(mut self, filters: impl Into<Vec<Filter>>) -> Self {
        self.filters = Some(Some(filters.into()));
        self
    }

    /// Sends `filters` as `null`, clearing it.
    #[must_use]
    pub fn clear_filters(mut self) -> Self {
        self.filters = Some(None);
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

impl crate::models::codec::Decode for UpdateMetric {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("amounts_in")?;
        let field_1 = fields.nullable("attributed_to")?;
        let field_2 = fields.nullable("breakdown_by")?;
        let field_3 = fields.nullable("description")?;
        let field_4 = fields.nullable("filters")?;
        let field_5 = fields.nullable("measures")?;
        let field_6 = fields.nullable("name")?;
        let field_7 = fields.nullable("unit_conversion")?;
        let field_8 = fields.nullable("unit_plural")?;
        let field_9 = fields.nullable("unit_singular")?;
        let rest = fields.rest()?;
        Ok(Self {
            amounts_in: field_0,
            attributed_to: field_1,
            breakdown_by: field_2,
            description: field_3,
            filters: field_4,
            measures: field_5,
            name: field_6,
            unit_conversion: field_7,
            unit_plural: field_8,
            unit_singular: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateMetric {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "amounts_in", &self.amounts_in)?;
        crate::models::codec::put_some(out, "attributed_to", &self.attributed_to)?;
        crate::models::codec::put_some(out, "breakdown_by", &self.breakdown_by)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "filters", &self.filters)?;
        crate::models::codec::put_some(out, "measures", &self.measures)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "unit_conversion", &self.unit_conversion)?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateMetric {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateMetric {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
