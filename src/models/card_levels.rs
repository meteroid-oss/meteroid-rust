// this file is @generated
use super::{card_level::CardLevel, levels_more::LevelsMore, metric_measure::MetricMeasure};

/// The usage levels a visitor picks between.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CardLevels {
    /// By the usage they include, smallest first.
    pub levels: Vec<CardLevel>,

    /// What its metric measures: for money, a level is an amount in the page's currency and its
    /// overage rate a share of the amount past it.
    pub measures: MetricMeasure,

    /// What the charge counts, as its metric names it.
    pub metric_name: Option<String>,

    /// A last stop past the largest level, sold by contacting sales; none when the ladder sells
    /// nothing so.
    pub more: Option<LevelsMore>,

    /// The charge's name.
    pub name: String,

    /// The metric's unit, for several ("tokens").
    pub unit_plural: Option<String>,

    /// The metric's unit, for one ("token").
    pub unit_singular: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CardLevels {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        levels: Vec<CardLevel>,
        measures: impl Into<MetricMeasure>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            levels,
            measures: measures.into(),
            metric_name: None,
            more: None,
            name: name.into(),
            unit_plural: None,
            unit_singular: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CardLevels {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("levels")?;
        let field_1 = fields.required("measures")?;
        let field_2 = fields.optional("metric_name")?;
        let field_3 = fields.optional("more")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.optional("unit_plural")?;
        let field_6 = fields.optional("unit_singular")?;
        let rest = fields.rest()?;
        Ok(Self {
            levels: field_0,
            measures: field_1,
            metric_name: field_2,
            more: field_3,
            name: field_4,
            unit_plural: field_5,
            unit_singular: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CardLevels {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("levels", &self.levels)?;
        out.put("measures", &self.measures)?;
        crate::models::codec::put_some(out, "metric_name", &self.metric_name)?;
        crate::models::codec::put_some(out, "more", &self.more)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "unit_plural", &self.unit_plural)?;
        crate::models::codec::put_some(out, "unit_singular", &self.unit_singular)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CardLevels {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CardLevels {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
