// this file is @generated

/// A floor on what a subscription is billed each period.
#[derive(Clone, Debug, PartialEq)]
pub struct Minimum {
    /// In minor units of `currency`.
    pub amount: i64,

    /// The version's currency; refused when another is sent.
    pub currency: Option<String>,

    /// The products whose charges count, by code; none: every charge.
    pub products: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Minimum {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            currency: None,
            products: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Sets `products`.
    #[must_use]
    pub fn products(mut self, products: impl Into<Vec<String>>) -> Self {
        self.products = Some(products.into());
        self
    }
}

impl crate::models::codec::Decode for Minimum {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("currency")?;
        let field_2 = fields.optional("products")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            currency: field_1,
            products: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Minimum {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "products", &self.products)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Minimum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Minimum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
