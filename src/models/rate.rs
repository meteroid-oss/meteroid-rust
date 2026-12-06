// this file is @generated

/// A key's rate in a currency from a day on.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Rate {
    /// Absent on a credit unit card.
    pub currency: Option<String>,

    /// The day it is in force from.
    pub effective_from: chrono::NaiveDate,

    /// A pattern per dimension: a value, a prefix ending in `*`, or `*`.
    pub key: Vec<String>,

    /// A free-text name of the key.
    pub label: Option<String>,

    /// Absent on a scheduled removal of the key.
    pub rate: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Rate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(effective_from: chrono::NaiveDate, key: Vec<String>) -> Self {
        Self {
            currency: None,
            effective_from,
            key,
            label: None,
            rate: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Rate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("currency")?;
        let field_1 = fields.required("effective_from")?;
        let field_2 = fields.required("key")?;
        let field_3 = fields.optional("label")?;
        let field_4 = fields.optional("rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            effective_from: field_1,
            key: field_2,
            label: field_3,
            rate: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Rate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("effective_from", &self.effective_from)?;
        out.put("key", &self.key)?;
        crate::models::codec::put_some(out, "label", &self.label)?;
        crate::models::codec::put_some(out, "rate", &self.rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Rate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Rate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
