// this file is @generated
use super::sub_line_tier::SubLineTier;

/// A part of a line: a tier of a seat or usage price, a package, a rate of one dimension value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubLine {
    /// In minor units, before discounts and tax.
    pub amount: i64,

    /// The dimension values a rate by dimension priced.
    pub dimensions: Option<std::collections::HashMap<String, String>>,

    /// Its id within its line: a credit note credits it by it (`lines[].sub_lines[].id`).
    pub id: String,

    /// As printed (`First 1000`, `Next 4000`, `Packs of 100`…).
    pub name: String,

    /// The units it prices, as a decimal string.
    pub quantity: rust_decimal::Decimal,

    /// A package price's usage before it was rounded up to whole packages.
    pub raw_usage: Option<rust_decimal::Decimal>,

    /// The tier it prices, on a tiered or volume price.
    pub tier: Option<SubLineTier>,

    /// In the currency's major unit.
    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubLine {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        id: impl Into<String>,
        name: impl Into<String>,
        quantity: rust_decimal::Decimal,
        unit_price: rust_decimal::Decimal,
    ) -> Self {
        Self {
            amount,
            dimensions: None,
            id: id.into(),
            name: name.into(),
            quantity,
            raw_usage: None,
            tier: None,
            unit_price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubLine {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("dimensions")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("quantity")?;
        let field_5 = fields.optional("raw_usage")?;
        let field_6 = fields.optional("tier")?;
        let field_7 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            dimensions: field_1,
            id: field_2,
            name: field_3,
            quantity: field_4,
            raw_usage: field_5,
            tier: field_6,
            unit_price: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubLine {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "dimensions", &self.dimensions)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "raw_usage", &self.raw_usage)?;
        crate::models::codec::put_some(out, "tier", &self.tier)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubLine {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubLine {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
