// this file is @generated
use super::{
    coupon_discount::CouponDiscount, coupon_id::CouponId, event_id::EventId, event_type::EventType,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CouponEvent {
    pub code: String,

    pub coupon_id: CouponId,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: String,

    pub disabled: bool,

    pub discount: CouponDiscount,

    /// Applies to billing periods starting within this many months of the first paid period;
    /// neither this nor `recurring_value`: forever.
    pub duration_months: Option<i32>,

    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Invoices it discounts on a subscription, for coupons made before `duration_months`.
    pub recurring_value: Option<i32>,

    pub redemption_limit: Option<i32>,

    pub reusable: bool,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        coupon_id: impl Into<CouponId>,
        created_at: chrono::DateTime<chrono::Utc>,
        description: impl Into<String>,
        disabled: bool,
        discount: impl Into<CouponDiscount>,
        reusable: bool,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            code: code.into(),
            coupon_id: coupon_id.into(),
            created_at,
            description: description.into(),
            disabled,
            discount: discount.into(),
            duration_months: None,
            expires_at: None,
            recurring_value: None,
            redemption_limit: None,
            reusable,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CouponEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("coupon_id")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("description")?;
        let field_4 = fields.required("disabled")?;
        let field_5 = fields.required("discount")?;
        let field_6 = fields.optional("duration_months")?;
        let field_7 = fields.optional("expires_at")?;
        let field_8 = fields.optional("recurring_value")?;
        let field_9 = fields.optional("redemption_limit")?;
        let field_10 = fields.required("reusable")?;
        let field_11 = fields.required("id")?;
        let field_12 = fields.required("timestamp")?;
        let field_13 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            coupon_id: field_1,
            created_at: field_2,
            description: field_3,
            disabled: field_4,
            discount: field_5,
            duration_months: field_6,
            expires_at: field_7,
            recurring_value: field_8,
            redemption_limit: field_9,
            reusable: field_10,
            id: field_11,
            timestamp: field_12,
            r#type: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CouponEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("coupon_id", &self.coupon_id)?;
        out.put("created_at", &self.created_at)?;
        out.put("description", &self.description)?;
        out.put("disabled", &self.disabled)?;
        out.put("discount", &self.discount)?;
        crate::models::codec::put_some(out, "duration_months", &self.duration_months)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "recurring_value", &self.recurring_value)?;
        crate::models::codec::put_some(out, "redemption_limit", &self.redemption_limit)?;
        out.put("reusable", &self.reusable)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CouponEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
