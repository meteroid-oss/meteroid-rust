// this file is @generated
use super::credit_unit_ref::CreditUnitRef;

/// An amount in minor units of its currency, or of its credit unit for usage priced in credit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageAmount {
    /// In minor units of `currency`, or of `credit_unit`.
    pub amount: i64,

    /// The credit unit; what credit leaves uncovered is invoiced in money, not counted here.
    pub credit_unit: Option<CreditUnitRef>,

    /// ISO 4217, for an amount in money; absent beside `credit_unit`.
    pub currency: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageAmount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            credit_unit: None,
            currency: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageAmount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.optional("currency")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            credit_unit: field_1,
            currency: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageAmount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageAmount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageAmount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
