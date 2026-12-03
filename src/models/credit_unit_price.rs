// this file is @generated

/// What one credit sells for in a currency. A price is never edited: setting a new one for the
/// same currency archives it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditUnitPrice {
    /// When a newer price, or its removal, replaced it; absent while active.
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// When the price was set.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// ISO 4217 code of the currency the unit sells in.
    pub currency: String,

    /// The price's id (`cup_…`).
    pub id: String,

    /// Major units of `currency` per credit, as a decimal string (e.g. "0.001").
    pub unit_price: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditUnitPrice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        id: impl Into<String>,
        unit_price: impl Into<String>,
    ) -> Self {
        Self {
            archived_at: None,
            created_at,
            currency: currency.into(),
            id: id.into(),
            unit_price: unit_price.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditUnitPrice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("archived_at")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived_at: field_0,
            created_at: field_1,
            currency: field_2,
            id: field_3,
            unit_price: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditUnitPrice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("id", &self.id)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditUnitPrice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditUnitPrice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
