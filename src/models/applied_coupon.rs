// this file is @generated
use super::{
    applied_coupon_id::AppliedCouponId, applied_coupon_status::AppliedCouponStatus,
    coupon_ref::CouponRef, duration_model::DurationModel, offer_ref::OfferRef,
};

/// A code redeemed on the subscription. A code with its own discount carries the discount as it
/// was redeemed (`id`, `duration`, its dates and `applied_count`); a code giving a catalog offer
/// names the offer, its grants carrying what it gives (`grants`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AppliedCoupon {
    /// Invoices it discounted; absent before the first.
    pub applied_count: Option<i32>,

    /// The coupon whose code was redeemed.
    pub coupon: CouponRef,

    /// How long it discounts, as redeemed (an edit of the coupon reaches later redemptions
    /// only); absent for credit and for a code giving an offer.
    pub duration: Option<DurationModel>,

    /// Exclusive: the day it stops discounting, for one lasting months.
    pub end_date: Option<chrono::NaiveDate>,

    /// The redemption of a code with its own discount, as a grant's `applied_coupon` names
    /// one; absent for a code giving a catalog offer.
    pub id: Option<AppliedCouponId>,

    /// The catalog offer the code gives; absent for a code with its own discount.
    pub offer: Option<OfferRef>,

    /// When the code was redeemed.
    pub redeemed_at: chrono::DateTime<chrono::Utc>,

    /// The first day of the first period it discounts.
    pub start_date: Option<chrono::NaiveDate>,

    /// Where the redemption stands.
    pub status: AppliedCouponStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AppliedCoupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        coupon: CouponRef,
        redeemed_at: chrono::DateTime<chrono::Utc>,
        status: impl Into<AppliedCouponStatus>,
    ) -> Self {
        Self {
            applied_count: None,
            coupon,
            duration: None,
            end_date: None,
            id: None,
            offer: None,
            redeemed_at,
            start_date: None,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AppliedCoupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("applied_count")?;
        let field_1 = fields.required("coupon")?;
        let field_2 = fields.optional("duration")?;
        let field_3 = fields.optional("end_date")?;
        let field_4 = fields.optional("id")?;
        let field_5 = fields.optional("offer")?;
        let field_6 = fields.required("redeemed_at")?;
        let field_7 = fields.optional("start_date")?;
        let field_8 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied_count: field_0,
            coupon: field_1,
            duration: field_2,
            end_date: field_3,
            id: field_4,
            offer: field_5,
            redeemed_at: field_6,
            start_date: field_7,
            status: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AppliedCoupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applied_count", &self.applied_count)?;
        out.put("coupon", &self.coupon)?;
        crate::models::codec::put_some(out, "duration", &self.duration)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        out.put("redeemed_at", &self.redeemed_at)?;
        crate::models::codec::put_some(out, "start_date", &self.start_date)?;
        out.put("status", &self.status)?;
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
