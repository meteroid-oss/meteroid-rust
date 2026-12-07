// this file is @generated

/// The overage price per credit in one currency: the usage charges' own, else the credit
/// unit's value there.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditOveragePrice {
    pub currency: String,

    /// Absent when none applies (credits past zero are then billed at nothing), or when it
    /// varies.
    pub price: Option<rust_decimal::Decimal>,

    /// The usage charges priced in the unit bill different prices.
    pub varies: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditOveragePrice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(currency: impl Into<String>, varies: bool) -> Self {
        Self {
            currency: currency.into(),
            price: None,
            varies,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `price`.
    #[must_use]
    pub fn price(mut self, price: impl Into<rust_decimal::Decimal>) -> Self {
        self.price = Some(price.into());
        self
    }
}

impl crate::models::codec::Decode for CreditOveragePrice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("currency")?;
        let field_1 = fields.optional("price")?;
        let field_2 = fields.required("varies")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            price: field_1,
            varies: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditOveragePrice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "price", &self.price)?;
        out.put("varies", &self.varies)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditOveragePrice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditOveragePrice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
