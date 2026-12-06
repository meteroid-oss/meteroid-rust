// this file is @generated
use super::cadence::Cadence;

/// The recurring fees billed on one cadence.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RecurringAmount {
    /// In minor units of the currency.
    pub amount: i64,

    /// How often it is billed.
    pub cadence: Cadence,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RecurringAmount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, cadence: impl Into<Cadence>) -> Self {
        Self {
            amount,
            cadence: cadence.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RecurringAmount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("cadence")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            cadence: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RecurringAmount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("cadence", &self.cadence)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RecurringAmount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RecurringAmount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
