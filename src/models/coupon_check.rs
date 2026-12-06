// this file is @generated
use super::{coupon_ref::CouponRef, coupon_refusal::CouponRefusal, offer_ref::OfferRef};

/// Whether a code would be redeemed, what it names and gives, or why it is refused.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CouponCheck {
    /// The coupon the code names; null when it names none.
    pub coupon: Option<CouponRef>,

    /// The catalog offer the coupon gives; null for a coupon with a discount of its own.
    pub offer: Option<OfferRef>,

    /// Null when `valid`.
    pub refusal: Option<CouponRefusal>,

    pub valid: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponCheck {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(valid: bool) -> Self {
        Self {
            coupon: None,
            offer: None,
            refusal: None,
            valid,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CouponCheck {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("coupon")?;
        let field_1 = fields.optional("offer")?;
        let field_2 = fields.optional("refusal")?;
        let field_3 = fields.required("valid")?;
        let rest = fields.rest()?;
        Ok(Self {
            coupon: field_0,
            offer: field_1,
            refusal: field_2,
            valid: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CouponCheck {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("coupon", &self.coupon)?;
        out.put("offer", &self.offer)?;
        out.put("refusal", &self.refusal)?;
        out.put("valid", &self.valid)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CouponCheck {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponCheck {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
