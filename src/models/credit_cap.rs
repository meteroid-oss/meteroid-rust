// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct CreditCap {
    /// Usage beyond the credit invoiced per billing period, in minor units of `denomination`.
    pub amount: i64,

    /// A currency or credit unit code.
    pub denomination: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditCap {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, denomination: impl Into<String>) -> Self {
        Self {
            amount,
            denomination: denomination.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditCap {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("denomination")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            denomination: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditCap {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("denomination", &self.denomination)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditCap {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditCap {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
