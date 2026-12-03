// this file is @generated
use super::credit_expiry_unit::CreditExpiryUnit;

/// How long funded credit stays spendable. BILLING_PERIOD takes value 1.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditPackExpiry {
    /// DAY, MONTH or BILLING_PERIOD.
    pub unit: CreditExpiryUnit,

    /// How many days or months; 1 for BILLING_PERIOD.
    pub value: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditPackExpiry {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(unit: impl Into<CreditExpiryUnit>, value: i32) -> Self {
        Self {
            unit: unit.into(),
            value,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditPackExpiry {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("unit")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            unit: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditPackExpiry {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("unit", &self.unit)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditPackExpiry {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditPackExpiry {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
