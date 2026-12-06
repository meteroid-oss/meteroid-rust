// this file is @generated

/// A merge patch: a field left out is unchanged, `null` clears it. In `prices`, a currency set
/// replaces its price (the previous one is kept for what pinned it) and `null` stops selling the
/// unit in that currency; currencies left out keep theirs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCreditUnit {
    pub name: Option<Option<String>>,

    pub plural_name: Option<Option<String>>,

    /// The prices to set, by currency; `null` archives a currency's price.
    pub prices: Option<Option<std::collections::HashMap<String, Option<rust_decimal::Decimal>>>>,

    /// The product its sales are booked under, by code or id; `null`: the unit is no longer sold.
    pub product: Option<Option<String>>,

    pub symbol: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateCreditUnit {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            name: None,
            plural_name: None,
            prices: None,
            product: None,
            symbol: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `plural_name`.
    #[must_use]
    pub fn plural_name(mut self, plural_name: impl Into<String>) -> Self {
        self.plural_name = Some(Some(plural_name.into()));
        self
    }

    /// Sends `plural_name` as `null`, clearing it.
    #[must_use]
    pub fn clear_plural_name(mut self) -> Self {
        self.plural_name = Some(None);
        self
    }

    /// Sets `prices`.
    #[must_use]
    pub fn prices(
        mut self,
        prices: impl Into<std::collections::HashMap<String, Option<rust_decimal::Decimal>>>,
    ) -> Self {
        self.prices = Some(Some(prices.into()));
        self
    }

    /// Sends `prices` as `null`, clearing it.
    #[must_use]
    pub fn clear_prices(mut self) -> Self {
        self.prices = Some(None);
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

impl crate::models::codec::Decode for UpdateCreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("name")?;
        let field_1 = fields.nullable("plural_name")?;
        let field_2 = fields.nullable("prices")?;
        let field_3 = fields.nullable("product")?;
        let field_4 = fields.nullable("symbol")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            plural_name: field_1,
            prices: field_2,
            product: field_3,
            symbol: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateCreditUnit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "plural_name", &self.plural_name)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::put_some(out, "symbol", &self.symbol)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateCreditUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateCreditUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
