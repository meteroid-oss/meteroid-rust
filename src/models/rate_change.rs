// this file is @generated

/// A key's rate in a currency as a batch changed it, from the batch's day.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RateChange {
    /// Absent on a credit unit card.
    pub currency: Option<String>,

    /// The rate the day before; none when the key had none.
    pub from: Option<rust_decimal::Decimal>,

    /// A pattern per dimension, in the card's order.
    pub key: Vec<String>,

    /// Absent: the key is removed from the day.
    pub to: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RateChange {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(key: Vec<String>) -> Self {
        Self {
            currency: None,
            from: None,
            key,
            to: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RateChange {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("currency")?;
        let field_1 = fields.optional("from")?;
        let field_2 = fields.required("key")?;
        let field_3 = fields.optional("to")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            from: field_1,
            key: field_2,
            to: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RateChange {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "from", &self.from)?;
        out.put("key", &self.key)?;
        crate::models::codec::put_some(out, "to", &self.to)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RateChange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RateChange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
