// this file is @generated
use super::coupon_ref::CouponRef;

/// A coupon the document applied.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DocumentCoupon {
    /// What it took off, in minor units, before tax.
    pub amount: i64,

    /// The coupon applied; none for a discount an offer gives without a code.
    pub coupon: Option<CouponRef>,

    /// Its name, as printed.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DocumentCoupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, name: impl Into<String>) -> Self {
        Self {
            amount,
            coupon: None,
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DocumentCoupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("coupon")?;
        let field_2 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            coupon: field_1,
            name: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DocumentCoupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "coupon", &self.coupon)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DocumentCoupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DocumentCoupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
