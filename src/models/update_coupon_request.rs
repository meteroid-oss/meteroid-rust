// this file is @generated
use super::{coupon_discount::CouponDiscount, plan_id::PlanId};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCouponRequest {
    /// Makes it last forever instead of a number of months. Not with `duration_months`.
    pub clear_duration_months: Option<bool>,

    pub description: Option<Option<String>>,

    pub discount: Option<Option<CouponDiscount>>,

    /// 1 to 120: applies to billing periods starting within this many months of the first paid
    /// period (see `Coupon.duration_months`). Not on a coupon counting invoices or a credit.
    /// Existing redemptions keep the months they were made with.
    pub duration_months: Option<Option<i32>>,

    pub plan_ids: Option<Option<Vec<PlanId>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateCouponRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            clear_duration_months: None,
            description: None,
            discount: None,
            duration_months: None,
            plan_ids: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `clear_duration_months`.
    #[must_use]
    pub fn clear_duration_months(mut self, clear_duration_months: impl Into<bool>) -> Self {
        self.clear_duration_months = Some(clear_duration_months.into());
        self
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

    /// Sets `discount`.
    #[must_use]
    pub fn discount(mut self, discount: impl Into<CouponDiscount>) -> Self {
        self.discount = Some(Some(discount.into()));
        self
    }

    /// Sends `discount` as `null`, clearing it.
    #[must_use]
    pub fn clear_discount(mut self) -> Self {
        self.discount = Some(None);
        self
    }

    /// Sets `duration_months`.
    #[must_use]
    pub fn duration_months(mut self, duration_months: impl Into<i32>) -> Self {
        self.duration_months = Some(Some(duration_months.into()));
        self
    }

    /// Sets `plan_ids`.
    #[must_use]
    pub fn plan_ids(mut self, plan_ids: impl Into<Vec<PlanId>>) -> Self {
        self.plan_ids = Some(Some(plan_ids.into()));
        self
    }

    /// Sends `plan_ids` as `null`, clearing it.
    #[must_use]
    pub fn clear_plan_ids(mut self) -> Self {
        self.plan_ids = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateCouponRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("clear_duration_months")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.nullable("discount")?;
        let field_3 = fields.nullable("duration_months")?;
        let field_4 = fields.nullable("plan_ids")?;
        let rest = fields.rest()?;
        Ok(Self {
            clear_duration_months: field_0,
            description: field_1,
            discount: field_2,
            duration_months: field_3,
            plan_ids: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateCouponRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "clear_duration_months", &self.clear_duration_months)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "discount", &self.discount)?;
        crate::models::codec::put_some(out, "duration_months", &self.duration_months)?;
        crate::models::codec::put_some(out, "plan_ids", &self.plan_ids)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateCouponRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateCouponRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
