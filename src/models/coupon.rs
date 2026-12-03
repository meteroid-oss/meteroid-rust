// this file is @generated
use super::{coupon_discount::CouponDiscount, coupon_id::CouponId, plan_id::PlanId};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Coupon {
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// A promotional-credit (`CREDIT`) code is stored upper-case; other codes as written. A code
    /// is redeemed by the coupon with exactly that code, else by the only live coupon equal to it
    /// ignoring the case of ASCII letters; several such coupons and no exact match make it
    /// ambiguous.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub disabled: bool,

    pub discount: CouponDiscount,

    /// Applies to billing periods starting within this many months of the first paid period: one
    /// whose service period (not invoice date) starts before that start plus these months. A free
    /// trial counts none; redemptions keep theirs. Neither this nor `recurring_value`: forever.
    pub duration_months: Option<i32>,

    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: CouponId,

    pub plan_ids: Vec<PlanId>,

    /// Invoices it discounts on a subscription, for coupons made before `duration_months`.
    pub recurring_value: Option<i32>,

    pub redemption_count: i32,

    pub redemption_limit: Option<i32>,

    pub reusable: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Coupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        disabled: bool,
        discount: impl Into<CouponDiscount>,
        id: impl Into<CouponId>,
        plan_ids: Vec<PlanId>,
        redemption_count: i32,
        reusable: bool,
    ) -> Self {
        Self {
            archived_at: None,
            code: code.into(),
            created_at,
            description: None,
            disabled,
            discount: discount.into(),
            duration_months: None,
            expires_at: None,
            id: id.into(),
            plan_ids,
            recurring_value: None,
            redemption_count,
            redemption_limit: None,
            reusable,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Coupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("archived_at")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.optional("description")?;
        let field_4 = fields.required("disabled")?;
        let field_5 = fields.required("discount")?;
        let field_6 = fields.optional("duration_months")?;
        let field_7 = fields.optional("expires_at")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("plan_ids")?;
        let field_10 = fields.optional("recurring_value")?;
        let field_11 = fields.required("redemption_count")?;
        let field_12 = fields.optional("redemption_limit")?;
        let field_13 = fields.required("reusable")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived_at: field_0,
            code: field_1,
            created_at: field_2,
            description: field_3,
            disabled: field_4,
            discount: field_5,
            duration_months: field_6,
            expires_at: field_7,
            id: field_8,
            plan_ids: field_9,
            recurring_value: field_10,
            redemption_count: field_11,
            redemption_limit: field_12,
            reusable: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Coupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("disabled", &self.disabled)?;
        out.put("discount", &self.discount)?;
        crate::models::codec::put_some(out, "duration_months", &self.duration_months)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("id", &self.id)?;
        out.put("plan_ids", &self.plan_ids)?;
        crate::models::codec::put_some(out, "recurring_value", &self.recurring_value)?;
        out.put("redemption_count", &self.redemption_count)?;
        crate::models::codec::put_some(out, "redemption_limit", &self.redemption_limit)?;
        out.put("reusable", &self.reusable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Coupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Coupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
