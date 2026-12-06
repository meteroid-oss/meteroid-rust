// this file is @generated

/// A credit unit to create, with its product and prices.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCreditUnit {
    /// 4 to 64 characters A-Z, 0-9 or `_`, starting with a letter (upper-cased); immutable.
    pub code: String,

    /// What one unit is called ("Credit"), at most 64 characters.
    pub name: String,

    /// What several units are called ("Credits"), at most 64 characters.
    pub plural_name: String,

    /// Decimal places of an amount in the unit, 0 to 6; immutable.
    pub precision: i32,

    /// The price of one unit per currency (`{"EUR": "0.01"}`).
    pub prices: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// The product its sales are booked under, by code or id; without one, top-ups of the unit
    /// are refused until it is set.
    pub product: Option<Option<String>>,

    /// Printed beside amounts in the unit, at most 8 characters; blank reads as none.
    pub symbol: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCreditUnit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        plural_name: impl Into<String>,
        precision: i32,
    ) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            plural_name: plural_name.into(),
            precision,
            prices: None,
            product: None,
            symbol: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `prices`.
    #[must_use]
    pub fn prices(
        mut self,
        prices: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.prices = Some(prices.into());
        self
    }

    /// Sets `product`.
    #[must_use]
    pub fn product(mut self, product: impl Into<String>) -> Self {
        self.product = Some(Some(product.into()));
        self
    }

    /// Sends `product` as `null`, clearing it.
    #[must_use]
    pub fn clear_product(mut self) -> Self {
        self.product = Some(None);
        self
    }

    /// Sets `symbol`.
    #[must_use]
    pub fn symbol(mut self, symbol: impl Into<String>) -> Self {
        self.symbol = Some(Some(symbol.into()));
        self
    }

    /// Sends `symbol` as `null`, clearing it.
    #[must_use]
    pub fn clear_symbol(mut self) -> Self {
        self.symbol = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateCreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("plural_name")?;
        let field_3 = fields.required("precision")?;
        let field_4 = fields.optional("prices")?;
        let field_5 = fields.nullable("product")?;
        let field_6 = fields.nullable("symbol")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            name: field_1,
            plural_name: field_2,
            precision: field_3,
            prices: field_4,
            product: field_5,
            symbol: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCreditUnit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("name", &self.name)?;
        out.put("plural_name", &self.plural_name)?;
        out.put("precision", &self.precision)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::put_some(out, "symbol", &self.symbol)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCreditUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCreditUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
