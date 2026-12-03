// this file is @generated

/// The new price of one credit in a currency.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditUnitPriceSetRequest {
    /// Major units of the currency per credit, as a decimal string: positive, at most 12 decimal
    /// places.
    pub unit_price: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditUnitPriceSetRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(unit_price: impl Into<String>) -> Self {
        Self {
            unit_price: unit_price.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditUnitPriceSetRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            unit_price: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditUnitPriceSetRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditUnitPriceSetRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditUnitPriceSetRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
