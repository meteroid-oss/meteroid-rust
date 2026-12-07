// this file is @generated

/// What the trial's end is estimated to charge first: the opening invoice billed from its end,
/// with coupons and tax as they stand and before any usage. An estimate: usage, coupons and tax
/// may change it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FirstChargeEstimate {
    /// In minor units of `currency`.
    pub amount: i64,

    /// ISO 4217.
    pub currency: String,

    /// The day it is charged: the trial's end.
    pub date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FirstChargeEstimate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, currency: impl Into<String>, date: chrono::NaiveDate) -> Self {
        Self {
            amount,
            currency: currency.into(),
            date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for FirstChargeEstimate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("date")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            currency: field_1,
            date: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FirstChargeEstimate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("currency", &self.currency)?;
        out.put("date", &self.date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FirstChargeEstimate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FirstChargeEstimate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
