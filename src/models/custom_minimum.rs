// this file is @generated

/// A minimum of its own in place of the plan's (Enterprise).
#[derive(Clone, Debug, PartialEq)]
pub struct CustomMinimum {
    /// Billed at least each period, in minor units of the subscription's currency.
    pub amount: i64,

    /// The products whose charges count, by code or id; every charge when left out.
    pub products: Option<Option<Vec<String>>>,

    /// `custom`: names this variant of `SubscriptionMinimumInput`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomMinimum {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            products: None,
            r#type: "custom".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `products`.
    #[must_use]
    pub fn products(mut self, products: impl Into<Vec<String>>) -> Self {
        self.products = Some(Some(products.into()));
        self
    }

    /// Sends `products` as `null`, clearing it.
    #[must_use]
    pub fn clear_products(mut self) -> Self {
        self.products = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CustomMinimum {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.nullable("products")?;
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

impl crate::models::codec::Encode for CustomMinimum {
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

impl serde::Serialize for CustomMinimum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomMinimum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
