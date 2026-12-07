// this file is @generated
use super::credit_unit_ref::CreditUnitRef;

/// An event's cost at the price in force, unrounded: a decimal string in the currency's (or the
/// credit unit's) major unit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EventCost {
    /// In the major unit of `currency` or `credit_unit`.
    pub amount_decimal: rust_decimal::Decimal,

    /// The credit unit, for usage priced in credit.
    pub credit_unit: Option<CreditUnitRef>,

    /// ISO 4217, for a cost in money; absent beside `credit_unit`.
    pub currency: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EventCost {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount_decimal: rust_decimal::Decimal) -> Self {
        Self {
            amount_decimal,
            credit_unit: None,
            currency: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EventCost {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.optional("currency")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            credit_unit: field_1,
            currency: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EventCost {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EventCost {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EventCost {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
