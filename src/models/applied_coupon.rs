// this file is @generated
use super::{applied_coupon_id::AppliedCouponId, coupon_id::CouponId};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AppliedCoupon {
    pub applied_amount: Option<rust_decimal::Decimal>,

    pub applied_count: Option<i32>,

    pub coupon_id: CouponId,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: AppliedCouponId,

    pub is_active: bool,

    pub last_applied_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AppliedCoupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        coupon_id: impl Into<CouponId>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<AppliedCouponId>,
        is_active: bool,
    ) -> Self {
        Self {
            applied_amount: None,
            applied_count: None,
            coupon_id: coupon_id.into(),
            created_at,
            id: id.into(),
            is_active,
            last_applied_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AppliedCoupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("applied_amount")?;
        let field_1 = fields.optional("applied_count")?;
        let field_2 = fields.required("coupon_id")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.required("is_active")?;
        let field_6 = fields.optional("last_applied_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied_amount: field_0,
            applied_count: field_1,
            coupon_id: field_2,
            created_at: field_3,
            id: field_4,
            is_active: field_5,
            last_applied_at: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AppliedCoupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applied_amount", &self.applied_amount)?;
        crate::models::codec::put_some(out, "applied_count", &self.applied_count)?;
        out.put("coupon_id", &self.coupon_id)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("is_active", &self.is_active)?;
        crate::models::codec::put_some(out, "last_applied_at", &self.last_applied_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AppliedCoupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AppliedCoupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
