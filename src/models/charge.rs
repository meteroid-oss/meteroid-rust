// this file is @generated
use super::{charge_price::ChargePrice, preset::Preset, quantity::Quantity, timing::Timing};

/// A product billed by a quantity, on a timing, at its prices. Responses always carry the
/// canonical composition (`quantity`, `timing`, `prices`) with `preset` as a hint; a request
/// may send a `preset` instead of `quantity` and `timing`. A charge without a quantity, a preset
/// or a price includes its product for free.
#[derive(Clone, Debug, PartialEq)]
pub struct Charge {
    /// Usage free each period before a per-unit price applies (metered quantities only).
    pub included: Option<rust_decimal::Decimal>,

    /// Unique within the version; the product's name when left out.
    pub name: Option<String>,

    /// The common composition the charge reads as; on a request, it fills `quantity` and
    /// `timing`.
    pub preset: Option<Preset>,

    /// One per option, currency and cadence, 100 at most; ordered by option position, currency,
    /// cadence. Empty: the product is included for free.
    pub prices: Option<Vec<ChargePrice>>,

    /// The product, by code or id; responses name it by code.
    pub product: String,

    /// How many units it bills; none on a charge that includes its product for free.
    pub quantity: Option<Quantity>,

    /// When it bills; left out of a request, as the quantity implies.
    pub timing: Option<Timing>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Charge {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(product: impl Into<String>) -> Self {
        Self {
            included: None,
            name: None,
            preset: None,
            prices: None,
            product: product.into(),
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

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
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

impl crate::models::codec::Decode for Charge {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("included")?;
        let field_1 = fields.optional("name")?;
        let field_2 = fields.optional("preset")?;
        let field_3 = fields.optional("prices")?;
        let field_4 = fields.required("product")?;
        let field_5 = fields.optional("quantity")?;
        let field_6 = fields.optional("timing")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            name: field_1,
            preset: field_2,
            prices: field_3,
            product: field_4,
            quantity: field_5,
            timing: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Charge {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "included", &self.included)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "preset", &self.preset)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        out.put("product", &self.product)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "timing", &self.timing)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Charge {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Charge {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
