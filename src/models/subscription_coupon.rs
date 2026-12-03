// this file is @generated
use super::{coupon_discount::CouponDiscount, coupon_id::CouponId};

/// Coupon as embedded in subscription details — a subset of the `Coupon` resource
/// returned by the coupons API.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionCoupon {
    pub code: String,

    pub description: String,

    pub disabled: bool,

    pub discount: CouponDiscount,

    /// Applies to billing periods starting within this many months of the first paid period, as
    /// redeemed; neither this nor `recurring_value`: forever.
    pub duration_months: Option<i32>,

    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: CouponId,

    pub recurring_value: Option<i32>,

    pub redemption_limit: Option<i32>,

    pub reusable: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionCoupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        description: impl Into<String>,
        disabled: bool,
        discount: impl Into<CouponDiscount>,
        id: impl Into<CouponId>,
        reusable: bool,
    ) -> Self {
        Self {
            code: code.into(),
            description: description.into(),
            disabled,
            discount: discount.into(),
            duration_months: None,
            expires_at: None,
            id: id.into(),
            recurring_value: None,
            redemption_limit: None,
            reusable,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionCoupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("description")?;
        let field_2 = fields.required("disabled")?;
        let field_3 = fields.required("discount")?;
        let field_4 = fields.optional("duration_months")?;
        let field_5 = fields.optional("expires_at")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.optional("recurring_value")?;
        let field_8 = fields.optional("redemption_limit")?;
        let field_9 = fields.required("reusable")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            description: field_1,
            disabled: field_2,
            discount: field_3,
            duration_months: field_4,
            expires_at: field_5,
            id: field_6,
            recurring_value: field_7,
            redemption_limit: field_8,
            reusable: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionCoupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("description", &self.description)?;
        out.put("disabled", &self.disabled)?;
        out.put("discount", &self.discount)?;
        crate::models::codec::put_some(out, "duration_months", &self.duration_months)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "recurring_value", &self.recurring_value)?;
        crate::models::codec::put_some(out, "redemption_limit", &self.redemption_limit)?;
        out.put("reusable", &self.reusable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionCoupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionCoupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
