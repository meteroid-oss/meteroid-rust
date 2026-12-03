// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubLineItem {
    pub id: String,

    pub name: String,

    pub quantity: rust_decimal::Decimal,

    pub total: i64,

    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubLineItem {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        quantity: rust_decimal::Decimal,
        total: i64,
        unit_price: rust_decimal::Decimal,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            quantity,
            total,
            unit_price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubLineItem {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("id")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("quantity")?;
        let field_3 = fields.required("total")?;
        let field_4 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            name: field_1,
            quantity: field_2,
            total: field_3,
            unit_price: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubLineItem {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("quantity", &self.quantity)?;
        out.put("total", &self.total)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubLineItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubLineItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
