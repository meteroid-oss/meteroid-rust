// this file is @generated
use super::credit_unit_ref::CreditUnitRef;

/// Usage priced in a credit unit: the line's money amounts carry only what the customer's
/// credits did not cover, billed at `rate`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LineCredits {
    /// The credit the line's usage consumed, in 10^-`precision` credit.
    pub consumed: i64,

    /// Of `consumed`, what the customer's credits paid.
    pub covered: i64,

    /// The credit unit the usage is priced in.
    pub credit_unit: CreditUnitRef,

    /// Credit amounts are integers in 10^-precision credit.
    pub precision: i32,

    /// The currency's major units per credit.
    pub rate: rust_decimal::Decimal,

    /// Credits per usage unit.
    pub unit_price: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LineCredits {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        consumed: i64,
        covered: i64,
        credit_unit: CreditUnitRef,
        precision: i32,
        rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            consumed,
            covered,
            credit_unit,
            precision,
            rate,
            unit_price: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LineCredits {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("consumed")?;
        let field_1 = fields.required("covered")?;
        let field_2 = fields.required("credit_unit")?;
        let field_3 = fields.required("precision")?;
        let field_4 = fields.required("rate")?;
        let field_5 = fields.optional("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            consumed: field_0,
            covered: field_1,
            credit_unit: field_2,
            precision: field_3,
            rate: field_4,
            unit_price: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LineCredits {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("consumed", &self.consumed)?;
        out.put("covered", &self.covered)?;
        out.put("credit_unit", &self.credit_unit)?;
        out.put("precision", &self.precision)?;
        out.put("rate", &self.rate)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LineCredits {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LineCredits {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
