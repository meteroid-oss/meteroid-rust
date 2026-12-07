// this file is @generated
use super::dimension_rate::DimensionRate;

/// Usage rated by a rate card's dated rates.
#[derive(Clone, Debug, PartialEq)]
pub struct RateCardModel {
    /// Scales every rate of the card (1.2: 20% over the card).
    pub multiplier: Option<rust_decimal::Decimal>,

    /// The price's own rate for these exact keys, in the card's dimensions, unscaled: it wins over
    /// the card's entry of the same key, never over a more specific one.
    pub overrides: Option<Vec<DimensionRate>>,

    /// The rate card, by code or id.
    pub rate_card: String,

    /// `rate_card`: names this variant of `PriceModel`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RateCardModel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(rate_card: impl Into<String>) -> Self {
        Self {
            multiplier: None,
            overrides: None,
            rate_card: rate_card.into(),
            r#type: "rate_card".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `multiplier`.
    #[must_use]
    pub fn multiplier(mut self, multiplier: impl Into<rust_decimal::Decimal>) -> Self {
        self.multiplier = Some(multiplier.into());
        self
    }

    /// Sets `overrides`.
    #[must_use]
    pub fn overrides(mut self, overrides: impl Into<Vec<DimensionRate>>) -> Self {
        self.overrides = Some(overrides.into());
        self
    }
}

impl crate::models::codec::Decode for RateCardModel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("multiplier")?;
        let field_1 = fields.optional("overrides")?;
        let field_2 = fields.required("rate_card")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            multiplier: field_0,
            overrides: field_1,
            rate_card: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RateCardModel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "multiplier", &self.multiplier)?;
        crate::models::codec::put_some(out, "overrides", &self.overrides)?;
        out.put("rate_card", &self.rate_card)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RateCardModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RateCardModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
