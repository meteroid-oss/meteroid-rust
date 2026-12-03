// this file is @generated
use super::{applied_coupon::AppliedCoupon, subscription_coupon::SubscriptionCoupon};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AppliedCouponDetailed {
    pub applied_coupon: AppliedCoupon,

    pub coupon: SubscriptionCoupon,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AppliedCouponDetailed {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(applied_coupon: AppliedCoupon, coupon: SubscriptionCoupon) -> Self {
        Self {
            applied_coupon,
            coupon,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AppliedCouponDetailed {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applied_coupon")?;
        let field_1 = fields.required("coupon")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied_coupon: field_0,
            coupon: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AppliedCouponDetailed {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applied_coupon", &self.applied_coupon)?;
        out.put("coupon", &self.coupon)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AppliedCouponDetailed {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AppliedCouponDetailed {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
