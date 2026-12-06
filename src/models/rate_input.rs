// this file is @generated

/// A key's rate to set from the batch's day.
#[derive(Clone, Debug, PartialEq)]
pub struct RateInput {
    /// Required on a money card, left out on a credit unit card.
    pub currency: Option<Option<String>>,

    /// A pattern per dimension, in the card's order: a value, a prefix ending in `*`, or `*`.
    pub key: Vec<String>,

    /// A free-text name of the key.
    pub label: Option<Option<String>>,

    /// Per `unit_size` units, a decimal string: in the currency's major unit on a money card, in
    /// credit units on a credit unit card.
    pub rate: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RateInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(key: Vec<String>, rate: rust_decimal::Decimal) -> Self {
        Self {
            currency: None,
            key,
            label: None,
            rate,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(Some(currency.into()));
        self
    }

    /// Sends `currency` as `null`, clearing it.
    #[must_use]
    pub fn clear_currency(mut self) -> Self {
        self.currency = Some(None);
        self
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(Some(label.into()));
        self
    }

    /// Sends `label` as `null`, clearing it.
    #[must_use]
    pub fn clear_label(mut self) -> Self {
        self.label = Some(None);
        self
    }
}

impl crate::models::codec::Decode for RateInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("currency")?;
        let field_1 = fields.required("key")?;
        let field_2 = fields.nullable("label")?;
        let field_3 = fields.required("rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            key: field_1,
            label: field_2,
            rate: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RateInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("key", &self.key)?;
        crate::models::codec::put_some(out, "label", &self.label)?;
        out.put("rate", &self.rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RateInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RateInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
