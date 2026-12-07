// this file is @generated
use super::{
    rollout_contract_cap::RolloutContractCap, rollout_negotiated_prices::RolloutNegotiatedPrices,
    rollout_review_default::RolloutReviewDefault, rollout_sales_led::RolloutSalesLed,
};

/// A setting left out takes its default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RolloutSettingsInput {
    /// No cap when left out.
    pub cap_percent: Option<Option<rust_decimal::Decimal>>,

    /// `contract_uplift` by default.
    pub contract_cap: Option<Option<RolloutContractCap>>,

    /// 6 by default, at most 36.
    pub delay_months: Option<Option<i32>>,

    /// `keep_discount` by default.
    pub negotiated: Option<Option<RolloutNegotiatedPrices>>,

    /// 30 by default, at most 365.
    pub notice_days: Option<Option<i32>>,

    /// True by default: customers are told of their change.
    pub notify: Option<Option<bool>>,

    /// False by default.
    pub ramp: Option<Option<bool>>,

    /// 14 by default, at most 90.
    pub review_days: Option<Option<i32>>,

    /// `keep` by default.
    pub review_default: Option<Option<RolloutReviewDefault>>,

    /// `owner_review` by default.
    pub sales_led: Option<Option<RolloutSalesLed>>,

    /// Left out, no increase is delayed.
    pub shock_percent: Option<Option<i32>>,

    pub start_after: Option<Option<chrono::NaiveDate>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RolloutSettingsInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            cap_percent: None,
            contract_cap: None,
            delay_months: None,
            negotiated: None,
            notice_days: None,
            notify: None,
            ramp: None,
            review_days: None,
            review_default: None,
            sales_led: None,
            shock_percent: None,
            start_after: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `cap_percent`.
    #[must_use]
    pub fn cap_percent(mut self, cap_percent: impl Into<rust_decimal::Decimal>) -> Self {
        self.cap_percent = Some(Some(cap_percent.into()));
        self
    }

    /// Sends `cap_percent` as `null`, clearing it.
    #[must_use]
    pub fn clear_cap_percent(mut self) -> Self {
        self.cap_percent = Some(None);
        self
    }

    /// Sets `contract_cap`.
    #[must_use]
    pub fn contract_cap(mut self, contract_cap: impl Into<RolloutContractCap>) -> Self {
        self.contract_cap = Some(Some(contract_cap.into()));
        self
    }

    /// Sends `contract_cap` as `null`, clearing it.
    #[must_use]
    pub fn clear_contract_cap(mut self) -> Self {
        self.contract_cap = Some(None);
        self
    }

    /// Sets `delay_months`.
    #[must_use]
    pub fn delay_months(mut self, delay_months: impl Into<i32>) -> Self {
        self.delay_months = Some(Some(delay_months.into()));
        self
    }

    /// Sends `delay_months` as `null`, clearing it.
    #[must_use]
    pub fn clear_delay_months(mut self) -> Self {
        self.delay_months = Some(None);
        self
    }

    /// Sets `negotiated`.
    #[must_use]
    pub fn negotiated(mut self, negotiated: impl Into<RolloutNegotiatedPrices>) -> Self {
        self.negotiated = Some(Some(negotiated.into()));
        self
    }

    /// Sends `negotiated` as `null`, clearing it.
    #[must_use]
    pub fn clear_negotiated(mut self) -> Self {
        self.negotiated = Some(None);
        self
    }

    /// Sets `notice_days`.
    #[must_use]
    pub fn notice_days(mut self, notice_days: impl Into<i32>) -> Self {
        self.notice_days = Some(Some(notice_days.into()));
        self
    }

    /// Sends `notice_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_notice_days(mut self) -> Self {
        self.notice_days = Some(None);
        self
    }

    /// Sets `notify`.
    #[must_use]
    pub fn notify(mut self, notify: impl Into<bool>) -> Self {
        self.notify = Some(Some(notify.into()));
        self
    }

    /// Sends `notify` as `null`, clearing it.
    #[must_use]
    pub fn clear_notify(mut self) -> Self {
        self.notify = Some(None);
        self
    }

    /// Sets `ramp`.
    #[must_use]
    pub fn ramp(mut self, ramp: impl Into<bool>) -> Self {
        self.ramp = Some(Some(ramp.into()));
        self
    }

    /// Sends `ramp` as `null`, clearing it.
    #[must_use]
    pub fn clear_ramp(mut self) -> Self {
        self.ramp = Some(None);
        self
    }

    /// Sets `review_days`.
    #[must_use]
    pub fn review_days(mut self, review_days: impl Into<i32>) -> Self {
        self.review_days = Some(Some(review_days.into()));
        self
    }

    /// Sends `review_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_review_days(mut self) -> Self {
        self.review_days = Some(None);
        self
    }

    /// Sets `review_default`.
    #[must_use]
    pub fn review_default(mut self, review_default: impl Into<RolloutReviewDefault>) -> Self {
        self.review_default = Some(Some(review_default.into()));
        self
    }

    /// Sends `review_default` as `null`, clearing it.
    #[must_use]
    pub fn clear_review_default(mut self) -> Self {
        self.review_default = Some(None);
        self
    }

    /// Sets `sales_led`.
    #[must_use]
    pub fn sales_led(mut self, sales_led: impl Into<RolloutSalesLed>) -> Self {
        self.sales_led = Some(Some(sales_led.into()));
        self
    }

    /// Sends `sales_led` as `null`, clearing it.
    #[must_use]
    pub fn clear_sales_led(mut self) -> Self {
        self.sales_led = Some(None);
        self
    }

    /// Sets `shock_percent`.
    #[must_use]
    pub fn shock_percent(mut self, shock_percent: impl Into<i32>) -> Self {
        self.shock_percent = Some(Some(shock_percent.into()));
        self
    }

    /// Sends `shock_percent` as `null`, clearing it.
    #[must_use]
    pub fn clear_shock_percent(mut self) -> Self {
        self.shock_percent = Some(None);
        self
    }

    /// Sets `start_after`.
    #[must_use]
    pub fn start_after(mut self, start_after: impl Into<chrono::NaiveDate>) -> Self {
        self.start_after = Some(Some(start_after.into()));
        self
    }

    /// Sends `start_after` as `null`, clearing it.
    #[must_use]
    pub fn clear_start_after(mut self) -> Self {
        self.start_after = Some(None);
        self
    }
}

impl crate::models::codec::Decode for RolloutSettingsInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("cap_percent")?;
        let field_1 = fields.nullable("contract_cap")?;
        let field_2 = fields.nullable("delay_months")?;
        let field_3 = fields.nullable("negotiated")?;
        let field_4 = fields.nullable("notice_days")?;
        let field_5 = fields.nullable("notify")?;
        let field_6 = fields.nullable("ramp")?;
        let field_7 = fields.nullable("review_days")?;
        let field_8 = fields.nullable("review_default")?;
        let field_9 = fields.nullable("sales_led")?;
        let field_10 = fields.nullable("shock_percent")?;
        let field_11 = fields.nullable("start_after")?;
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

impl crate::models::codec::Encode for RolloutSettingsInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cap_percent", &self.cap_percent)?;
        crate::models::codec::put_some(out, "contract_cap", &self.contract_cap)?;
        crate::models::codec::put_some(out, "delay_months", &self.delay_months)?;
        crate::models::codec::put_some(out, "negotiated", &self.negotiated)?;
        crate::models::codec::put_some(out, "notice_days", &self.notice_days)?;
        crate::models::codec::put_some(out, "notify", &self.notify)?;
        crate::models::codec::put_some(out, "ramp", &self.ramp)?;
        crate::models::codec::put_some(out, "review_days", &self.review_days)?;
        crate::models::codec::put_some(out, "review_default", &self.review_default)?;
        crate::models::codec::put_some(out, "sales_led", &self.sales_led)?;
        crate::models::codec::put_some(out, "shock_percent", &self.shock_percent)?;
        crate::models::codec::put_some(out, "start_after", &self.start_after)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RolloutSettingsInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RolloutSettingsInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
