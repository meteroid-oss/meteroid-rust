// this file is @generated
use super::recurring_amount::RecurringAmount;

/// What the subscription bills once its trial ends: its recurring fees per cadence, before
/// coupons, usage and tax.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AfterTrial {
    /// ISO 4217.
    pub currency: String,

    /// One per cadence, the subscription's own first; empty when only usage is billed.
    pub recurring: Vec<RecurringAmount>,

    /// The trial's end, when billing starts.
    pub start_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AfterTrial {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        recurring: Vec<RecurringAmount>,
        start_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            currency: currency.into(),
            recurring,
            start_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AfterTrial {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("currency")?;
        let field_1 = fields.required("recurring")?;
        let field_2 = fields.required("start_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            recurring: field_1,
            start_date: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AfterTrial {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("currency", &self.currency)?;
        out.put("recurring", &self.recurring)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AfterTrial {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AfterTrial {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
