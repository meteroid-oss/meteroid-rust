// this file is @generated
use super::{
    coupon_ref::CouponRef, offer_grant_source_type::OfferGrantSourceType, offer_ref::OfferRef,
};

/// Where a subscription's grant came from: the offer applied, and the coupon whose code gave it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferGrantSource {
    /// The coupon redeemed; null when no code gave it.
    pub coupon: Option<CouponRef>,

    pub offer: OfferRef,

    pub r#type: OfferGrantSourceType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferGrantSource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(offer: OfferRef, r#type: impl Into<OfferGrantSourceType>) -> Self {
        Self {
            coupon: None,
            offer,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferGrantSource {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("coupon")?;
        let field_1 = fields.required("offer")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            coupon: field_0,
            offer: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferGrantSource {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("coupon", &self.coupon)?;
        out.put("offer", &self.offer)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferGrantSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferGrantSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
