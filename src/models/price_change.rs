// this file is @generated
use super::price_change_line::PriceChangeLine;

/// A rollout's price change on a subscription: its date, its prices before and after, and a
/// billing period's recurring amount before and after (coupons taken off, usage aside).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PriceChange {
    pub after_amount: Option<i64>,

    /// In minor units; absent when the date is past what can be projected.
    pub before_amount: Option<i64>,

    /// ISO 4217: the prices' and the amounts'.
    pub currency: String,

    /// When the whole change is in force: a renewal, or a contract's term end.
    pub effective_date: chrono::NaiveDate,

    /// A ramp's first step, in minor units.
    pub first_step_amount: Option<i64>,

    pub lines: Vec<PriceChangeLine>,

    /// Months in the billing period the amounts are of.
    pub period_months: i32,

    /// A ramp's first step, half of each price change, before `effective_date`.
    pub ramp_from: Option<chrono::NaiveDate>,

    /// The rollout's id.
    pub rollout: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceChange {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        effective_date: chrono::NaiveDate,
        lines: Vec<PriceChangeLine>,
        period_months: i32,
        rollout: impl Into<String>,
    ) -> Self {
        Self {
            after_amount: None,
            before_amount: None,
            currency: currency.into(),
            effective_date,
            first_step_amount: None,
            lines,
            period_months,
            ramp_from: None,
            rollout: rollout.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PriceChange {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("after_amount")?;
        let field_1 = fields.optional("before_amount")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("effective_date")?;
        let field_4 = fields.optional("first_step_amount")?;
        let field_5 = fields.required("lines")?;
        let field_6 = fields.required("period_months")?;
        let field_7 = fields.optional("ramp_from")?;
        let field_8 = fields.required("rollout")?;
        let rest = fields.rest()?;
        Ok(Self {
            after_amount: field_0,
            before_amount: field_1,
            currency: field_2,
            effective_date: field_3,
            first_step_amount: field_4,
            lines: field_5,
            period_months: field_6,
            ramp_from: field_7,
            rollout: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceChange {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "after_amount", &self.after_amount)?;
        crate::models::codec::put_some(out, "before_amount", &self.before_amount)?;
        out.put("currency", &self.currency)?;
        out.put("effective_date", &self.effective_date)?;
        crate::models::codec::put_some(out, "first_step_amount", &self.first_step_amount)?;
        out.put("lines", &self.lines)?;
        out.put("period_months", &self.period_months)?;
        crate::models::codec::put_some(out, "ramp_from", &self.ramp_from)?;
        out.put("rollout", &self.rollout)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceChange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceChange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
