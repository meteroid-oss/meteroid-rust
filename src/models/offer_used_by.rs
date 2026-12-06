// this file is @generated
use super::{coupon_ref::CouponRef, plan_ref::PlanRef};

/// What gives the offer: the plans naming it as their start offer, the coupons whose code gives
/// it; and how many subscriptions were given it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferUsedBy {
    pub coupons: Vec<CouponRef>,

    pub plans: Vec<PlanRef>,

    /// Subscriptions given it, those that never started aside.
    pub subscriptions: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferUsedBy {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(coupons: Vec<CouponRef>, plans: Vec<PlanRef>, subscriptions: i64) -> Self {
        Self {
            coupons,
            plans,
            subscriptions,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferUsedBy {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("coupons")?;
        let field_1 = fields.required("plans")?;
        let field_2 = fields.required("subscriptions")?;
        let rest = fields.rest()?;
        Ok(Self {
            coupons: field_0,
            plans: field_1,
            subscriptions: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferUsedBy {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("coupons", &self.coupons)?;
        out.put("plans", &self.plans)?;
        out.put("subscriptions", &self.subscriptions)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferUsedBy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferUsedBy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
