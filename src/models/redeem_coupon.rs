// this file is @generated

/// A coupon's code redeemed on a running subscription.
#[derive(Clone, Debug, PartialEq)]
pub struct RedeemCoupon {
    /// The coupon's id (`cou_…`), else its code.
    pub coupon: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RedeemCoupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(coupon: impl Into<String>) -> Self {
        Self {
            coupon: coupon.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RedeemCoupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("coupon")?;
        let rest = fields.rest()?;
        Ok(Self {
            coupon: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RedeemCoupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("coupon", &self.coupon)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RedeemCoupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RedeemCoupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
