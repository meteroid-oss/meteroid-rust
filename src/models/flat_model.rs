// this file is @generated

/// One price, whatever the quantity (which is 1).
#[derive(Clone, Debug, PartialEq)]
pub struct FlatModel {
    /// A decimal string in the currency's major unit.
    pub price: rust_decimal::Decimal,

    /// `flat`: names this variant of `PriceModel`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FlatModel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(price: rust_decimal::Decimal) -> Self {
        Self {
            price,
            r#type: "flat".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for FlatModel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("price")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            price: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FlatModel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("price", &self.price)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FlatModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FlatModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
