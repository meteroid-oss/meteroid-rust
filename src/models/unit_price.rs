// this file is @generated

/// The price this customer agreed for one credit of a unit, in major units of `currency`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UnitPrice {
    /// The customer's currency (ISO 4217).
    pub currency: String,

    /// The price of one credit, a decimal string.
    pub price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UnitPrice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(currency: impl Into<String>, price: rust_decimal::Decimal) -> Self {
        Self {
            currency: currency.into(),
            price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UnitPrice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("currency")?;
        let field_1 = fields.required("price")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            price: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UnitPrice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("currency", &self.currency)?;
        out.put("price", &self.price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UnitPrice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UnitPrice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
