// this file is @generated
use super::{dimension_rate::DimensionRate, rate_card_unmatched::RateCardUnmatched};

/// Usage rated by its dimensions at rates the price holds, matched as a rate card's keys are:
/// the most specific key wins. Rates a matrix can hold are returned as MATRIX.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionRatesPlanPricing {
    /// In the order that decides between keys equally specific on an earlier one.
    pub dimensions: Vec<String>,

    pub on_unmatched: Option<RateCardUnmatched>,

    pub rates: Vec<DimensionRate>,

    pub r#type: String,

    /// Rates are per this many units of the metric (1000000: per 1M tokens); 1 when absent.
    pub unit_size: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DimensionRatesPlanPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(dimensions: Vec<String>, rates: Vec<DimensionRate>) -> Self {
        Self {
            dimensions,
            on_unmatched: None,
            rates,
            r#type: "DIMENSION_RATES".into(),
            unit_size: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `on_unmatched`.
    #[must_use]
    pub fn on_unmatched(mut self, on_unmatched: impl Into<RateCardUnmatched>) -> Self {
        self.on_unmatched = Some(on_unmatched.into());
        self
    }

    /// Sets `unit_size`.
    #[must_use]
    pub fn unit_size(mut self, unit_size: impl Into<rust_decimal::Decimal>) -> Self {
        self.unit_size = Some(unit_size.into());
        self
    }
}

impl crate::models::codec::Decode for DimensionRatesPlanPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("dimensions")?;
        let field_1 = fields.optional("on_unmatched")?;
        let field_2 = fields.required("rates")?;
        let field_3 = fields.required("type")?;
        let field_4 = fields.optional("unit_size")?;
        let rest = fields.rest()?;
        Ok(Self {
            dimensions: field_0,
            on_unmatched: field_1,
            rates: field_2,
            r#type: field_3,
            unit_size: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DimensionRatesPlanPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("dimensions", &self.dimensions)?;
        crate::models::codec::put_some(out, "on_unmatched", &self.on_unmatched)?;
        out.put("rates", &self.rates)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "unit_size", &self.unit_size)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DimensionRatesPlanPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DimensionRatesPlanPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
