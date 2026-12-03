// this file is @generated

/// Usage rated by a rate card's entries in force each day, each rate scaled by `multiplier`.
#[derive(Clone, Debug, PartialEq)]
pub struct RateCardPricing {
    pub multiplier: Option<rust_decimal::Decimal>,

    pub rate_card_id: String,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RateCardPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(rate_card_id: impl Into<String>) -> Self {
        Self {
            multiplier: None,
            rate_card_id: rate_card_id.into(),
            r#type: "RATE_CARD".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `multiplier`.
    #[must_use]
    pub fn multiplier(mut self, multiplier: impl Into<rust_decimal::Decimal>) -> Self {
        self.multiplier = Some(multiplier.into());
        self
    }
}

impl crate::models::codec::Decode for RateCardPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("multiplier")?;
        let field_1 = fields.required("rate_card_id")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            multiplier: field_0,
            rate_card_id: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RateCardPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "multiplier", &self.multiplier)?;
        out.put("rate_card_id", &self.rate_card_id)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RateCardPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RateCardPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
