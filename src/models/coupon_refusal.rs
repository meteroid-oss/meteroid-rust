// this file is @generated
use super::{coupon_refusal_code::CouponRefusalCode, coupon_refusal_reason::CouponRefusalReason};

/// A code's refusal, as its redemption would answer it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CouponRefusal {
    pub code: CouponRefusalCode,

    /// What is wrong, in English, for a person to read; it may change at any time.
    pub message: String,

    pub reason: Option<CouponRefusalReason>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponRefusal {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<CouponRefusalCode>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            reason: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CouponRefusal {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("message")?;
        let field_2 = fields.optional("reason")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            message: field_1,
            reason: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CouponRefusal {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("message", &self.message)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CouponRefusal {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponRefusal {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
