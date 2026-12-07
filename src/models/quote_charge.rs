// this file is @generated
use super::{
    add_on_ref::AddOnRef, charge_price::ChargePrice, preset::Preset, quantity::Quantity,
    quote_charge_origin::QuoteChargeOrigin, timing::Timing,
};

/// A charge the quote sells, as a plan's charge reads: its one price is the one quoted.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuoteCharge {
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

    pub add_on: Option<AddOnRef>,

    /// The discount taken off its list price on the document, in percent.
    pub discount_percent: Option<rust_decimal::Decimal>,

    pub origin: QuoteChargeOrigin,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteCharge {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(product: impl Into<String>, origin: impl Into<QuoteChargeOrigin>) -> Self {
        Self {
            included: None,
            name: None,
            preset: None,
            prices: None,
            product: product.into(),
            quantity: None,
            timing: None,
            add_on: None,
            discount_percent: None,
            origin: origin.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteCharge {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("included")?;
        let field_1 = fields.optional("name")?;
        let field_2 = fields.optional("preset")?;
        let field_3 = fields.optional("prices")?;
        let field_4 = fields.required("product")?;
        let field_5 = fields.optional("quantity")?;
        let field_6 = fields.optional("timing")?;
        let field_7 = fields.optional("add_on")?;
        let field_8 = fields.optional("discount_percent")?;
        let field_9 = fields.required("origin")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            name: field_1,
            preset: field_2,
            prices: field_3,
            product: field_4,
            quantity: field_5,
            timing: field_6,
            add_on: field_7,
            discount_percent: field_8,
            origin: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteCharge {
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
        crate::models::codec::put_some(out, "add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "discount_percent", &self.discount_percent)?;
        out.put("origin", &self.origin)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteCharge {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteCharge {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
