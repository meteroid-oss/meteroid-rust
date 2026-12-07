// this file is @generated

/// This amount per period, in minor units, on `products` (by id or code; every charge when
/// empty).
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseMinimumAmountVariant {
    pub amount: i64,

    pub products: Option<Vec<String>>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseMinimumAmountVariant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            products: None,
            r#type: "amount".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `products`.
    #[must_use]
    pub fn products(mut self, products: impl Into<Vec<String>>) -> Self {
        self.products = Some(products.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseMinimumAmountVariant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("products")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            products: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseMinimumAmountVariant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "products", &self.products)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseMinimumAmountVariant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseMinimumAmountVariant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
