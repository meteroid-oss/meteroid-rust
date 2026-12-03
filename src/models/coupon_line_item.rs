// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CouponLineItem {
    pub coupon_id: String,

    pub name: String,

    pub total: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponLineItem {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(coupon_id: impl Into<String>, name: impl Into<String>, total: i64) -> Self {
        Self {
            coupon_id: coupon_id.into(),
            name: name.into(),
            total,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CouponLineItem {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("coupon_id")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("total")?;
        let rest = fields.rest()?;
        Ok(Self {
            coupon_id: field_0,
            name: field_1,
            total: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CouponLineItem {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("coupon_id", &self.coupon_id)?;
        out.put("name", &self.name)?;
        out.put("total", &self.total)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CouponLineItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponLineItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
