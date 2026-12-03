// this file is @generated
use super::billing_period_enum::BillingPeriodEnum;

#[derive(Clone, Debug, PartialEq)]
pub struct TermRate {
    pub price: rust_decimal::Decimal,

    pub term: BillingPeriodEnum,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TermRate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(price: rust_decimal::Decimal, term: impl Into<BillingPeriodEnum>) -> Self {
        Self {
            price,
            term: term.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TermRate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("price")?;
        let field_1 = fields.required("term")?;
        let rest = fields.rest()?;
        Ok(Self {
            price: field_0,
            term: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TermRate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("price", &self.price)?;
        out.put("term", &self.term)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TermRate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TermRate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
