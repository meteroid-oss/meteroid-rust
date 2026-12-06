// this file is @generated
use super::{charge_price::ChargePrice, preset::Preset, quantity::Quantity, timing::Timing};

/// A charge for a product the phase makes, in the plan's product family and outside the
/// catalog, when the phase is set: a charge's composition and its one price in the
/// subscription's currency.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseNewProduct {
    /// Usage free each period before a per-unit price applies (metered quantities only).
    pub included: Option<rust_decimal::Decimal>,

    /// The product's name, 1 to 255 characters; the charge's too.
    pub name: String,

    pub preset: Option<Preset>,

    /// One, in the subscription's currency, `*`.
    pub prices: Option<Vec<ChargePrice>>,

    pub quantity: Option<Quantity>,

    pub timing: Option<Timing>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseNewProduct {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            included: None,
            name: name.into(),
            preset: None,
            prices: None,
            quantity: None,
            timing: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `included`.
    #[must_use]
    pub fn included(mut self, included: impl Into<rust_decimal::Decimal>) -> Self {
        self.included = Some(included.into());
        self
    }

    /// Sets `preset`.
    #[must_use]
    pub fn preset(mut self, preset: impl Into<Preset>) -> Self {
        self.preset = Some(preset.into());
        self
    }

    /// Sets `prices`.
    #[must_use]
    pub fn prices(mut self, prices: impl Into<Vec<ChargePrice>>) -> Self {
        self.prices = Some(prices.into());
        self
    }

    /// Sets `quantity`.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<Quantity>) -> Self {
        self.quantity = Some(quantity.into());
        self
    }

    /// Sets `timing`.
    #[must_use]
    pub fn timing(mut self, timing: impl Into<Timing>) -> Self {
        self.timing = Some(timing.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseNewProduct {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("included")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.optional("preset")?;
        let field_3 = fields.optional("prices")?;
        let field_4 = fields.optional("quantity")?;
        let field_5 = fields.optional("timing")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            name: field_1,
            preset: field_2,
            prices: field_3,
            quantity: field_4,
            timing: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseNewProduct {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "included", &self.included)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "preset", &self.preset)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "timing", &self.timing)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseNewProduct {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseNewProduct {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
