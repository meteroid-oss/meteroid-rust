// this file is @generated

/// An amount in minor units of its currency.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Money {
    /// In minor units: `4900` is 49.00.
    pub amount: i64,

    /// ISO 4217.
    pub currency: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Money {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, currency: impl Into<String>) -> Self {
        Self {
            amount,
            currency: currency.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Money {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("currency")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            currency: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Money {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Money {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Money {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
