// this file is @generated
use super::{coupon_discount::CouponDiscount, plan_id::PlanId};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateCouponRequest {
    /// 1 to 64 ASCII letters, digits, hyphens or underscores. A promotional-credit (`CREDIT`) code
    /// is stored upper-case. Codes are matched as described on `Coupon.code`.
    pub code: String,

    pub description: Option<Option<String>>,

    pub discount: CouponDiscount,

    /// 1 to 120: applies to billing periods starting within this many months of the first paid
    /// period (see `Coupon.duration_months`). Not with `recurring_value`.
    pub duration_months: Option<Option<i32>>,

    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    pub plan_ids: Option<Vec<PlanId>>,

    /// Invoices it discounts on a subscription. Not with `duration_months`.
    pub recurring_value: Option<Option<i32>>,

    pub redemption_limit: Option<Option<i32>>,

    /// Whether one customer may redeem the coupon more than once. Must be false for a
    /// promotional-credit (`CREDIT`) coupon.
    pub reusable: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCouponRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>, discount: impl Into<CouponDiscount>) -> Self {
        Self {
            code: code.into(),
            description: None,
            discount: discount.into(),
            duration_months: None,
            expires_at: None,
            plan_ids: None,
            recurring_value: None,
            redemption_limit: None,
            reusable: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `duration_months`.
    #[must_use]
    pub fn duration_months(mut self, duration_months: impl Into<i32>) -> Self {
        self.duration_months = Some(Some(duration_months.into()));
        self
    }

    /// Sends `duration_months` as `null`, clearing it.
    #[must_use]
    pub fn clear_duration_months(mut self) -> Self {
        self.duration_months = Some(None);
        self
    }

    /// Sets `expires_at`.
    #[must_use]
    pub fn expires_at(mut self, expires_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires_at = Some(Some(expires_at.into()));
        self
    }

    /// Sends `expires_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_expires_at(mut self) -> Self {
        self.expires_at = Some(None);
        self
    }

    /// Sets `plan_ids`.
    #[must_use]
    pub fn plan_ids(mut self, plan_ids: impl Into<Vec<PlanId>>) -> Self {
        self.plan_ids = Some(plan_ids.into());
        self
    }

    /// Sets `recurring_value`.
    #[must_use]
    pub fn recurring_value(mut self, recurring_value: impl Into<i32>) -> Self {
        self.recurring_value = Some(Some(recurring_value.into()));
        self
    }

    /// Sends `recurring_value` as `null`, clearing it.
    #[must_use]
    pub fn clear_recurring_value(mut self) -> Self {
        self.recurring_value = Some(None);
        self
    }

    /// Sets `redemption_limit`.
    #[must_use]
    pub fn redemption_limit(mut self, redemption_limit: impl Into<i32>) -> Self {
        self.redemption_limit = Some(Some(redemption_limit.into()));
        self
    }

    /// Sends `redemption_limit` as `null`, clearing it.
    #[must_use]
    pub fn clear_redemption_limit(mut self) -> Self {
        self.redemption_limit = Some(None);
        self
    }

    /// Sets `reusable`.
    #[must_use]
    pub fn reusable(mut self, reusable: impl Into<bool>) -> Self {
        self.reusable = Some(reusable.into());
        self
    }
}

impl crate::models::codec::Decode for CreateCouponRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.required("discount")?;
        let field_3 = fields.nullable("duration_months")?;
        let field_4 = fields.nullable("expires_at")?;
        let field_5 = fields.optional("plan_ids")?;
        let field_6 = fields.nullable("recurring_value")?;
        let field_7 = fields.nullable("redemption_limit")?;
        let field_8 = fields.optional("reusable")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            description: field_1,
            discount: field_2,
            duration_months: field_3,
            expires_at: field_4,
            plan_ids: field_5,
            recurring_value: field_6,
            redemption_limit: field_7,
            reusable: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCouponRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("discount", &self.discount)?;
        crate::models::codec::put_some(out, "duration_months", &self.duration_months)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "plan_ids", &self.plan_ids)?;
        crate::models::codec::put_some(out, "recurring_value", &self.recurring_value)?;
        crate::models::codec::put_some(out, "redemption_limit", &self.redemption_limit)?;
        crate::models::codec::put_some(out, "reusable", &self.reusable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCouponRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCouponRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
