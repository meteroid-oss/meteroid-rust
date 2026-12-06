// this file is @generated
use super::{
    rollout_contract_cap::RolloutContractCap, rollout_negotiated_prices::RolloutNegotiatedPrices,
    rollout_review_default::RolloutReviewDefault, rollout_sales_led::RolloutSalesLed,
};

/// How a rollout moves each subscription: dates, prices and who decides.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RolloutSettings {
    /// No price rises more than this percent.
    pub cap_percent: Option<rust_decimal::Decimal>,

    pub contract_cap: RolloutContractCap,

    pub delay_months: i32,

    pub negotiated: RolloutNegotiatedPrices,

    /// Days its customer is told ahead: nothing moves sooner.
    pub notice_days: i32,

    /// Whether customers are told of their change.
    pub notify: bool,

    /// Between half the shock line and it, half of each price change first.
    pub ramp: bool,

    /// Days an owner has to decide once scheduled.
    pub review_days: i32,

    pub review_default: RolloutReviewDefault,

    pub sales_led: RolloutSalesLed,

    /// Over it, a self-serve increase is delayed by `delay_months`; absent: never.
    pub shock_percent: Option<i32>,

    /// Nothing moves before it.
    pub start_after: Option<chrono::NaiveDate>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RolloutSettings {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        contract_cap: impl Into<RolloutContractCap>,
        delay_months: i32,
        negotiated: impl Into<RolloutNegotiatedPrices>,
        notice_days: i32,
        notify: bool,
        ramp: bool,
        review_days: i32,
        review_default: impl Into<RolloutReviewDefault>,
        sales_led: impl Into<RolloutSalesLed>,
    ) -> Self {
        Self {
            cap_percent: None,
            contract_cap: contract_cap.into(),
            delay_months,
            negotiated: negotiated.into(),
            notice_days,
            notify,
            ramp,
            review_days,
            review_default: review_default.into(),
            sales_led: sales_led.into(),
            shock_percent: None,
            start_after: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RolloutSettings {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("cap_percent")?;
        let field_1 = fields.required("contract_cap")?;
        let field_2 = fields.required("delay_months")?;
        let field_3 = fields.required("negotiated")?;
        let field_4 = fields.required("notice_days")?;
        let field_5 = fields.required("notify")?;
        let field_6 = fields.required("ramp")?;
        let field_7 = fields.required("review_days")?;
        let field_8 = fields.required("review_default")?;
        let field_9 = fields.required("sales_led")?;
        let field_10 = fields.optional("shock_percent")?;
        let field_11 = fields.optional("start_after")?;
        let rest = fields.rest()?;
        Ok(Self {
            cap_percent: field_0,
            contract_cap: field_1,
            delay_months: field_2,
            negotiated: field_3,
            notice_days: field_4,
            notify: field_5,
            ramp: field_6,
            review_days: field_7,
            review_default: field_8,
            sales_led: field_9,
            shock_percent: field_10,
            start_after: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RolloutSettings {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cap_percent", &self.cap_percent)?;
        out.put("contract_cap", &self.contract_cap)?;
        out.put("delay_months", &self.delay_months)?;
        out.put("negotiated", &self.negotiated)?;
        out.put("notice_days", &self.notice_days)?;
        out.put("notify", &self.notify)?;
        out.put("ramp", &self.ramp)?;
        out.put("review_days", &self.review_days)?;
        out.put("review_default", &self.review_default)?;
        out.put("sales_led", &self.sales_led)?;
        crate::models::codec::put_some(out, "shock_percent", &self.shock_percent)?;
        crate::models::codec::put_some(out, "start_after", &self.start_after)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RolloutSettings {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RolloutSettings {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
