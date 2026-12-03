// this file is @generated
use super::usage_cost_unit::UsageCostUnit;

/// Usage priced as its invoice line prices it, before discounts and credits: tax-inclusive when
/// the subscription's prices are.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageCost {
    pub amount: rust_decimal::Decimal,

    /// A currency code, or a credit unit code when `unit` is `CREDIT_UNIT`.
    pub currency: String,

    pub unit: UsageCostUnit,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageCost {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: rust_decimal::Decimal,
        currency: impl Into<String>,
        unit: impl Into<UsageCostUnit>,
    ) -> Self {
        Self {
            amount,
            currency: currency.into(),
            unit: unit.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageCost {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            currency: field_1,
            unit: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageCost {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("currency", &self.currency)?;
        out.put("unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageCost {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageCost {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
