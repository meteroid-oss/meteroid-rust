// this file is @generated
use super::{coupon::Coupon, pagination_response::PaginationResponse};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CouponListResponse {
    pub data: Vec<Coupon>,

    pub pagination_meta: PaginationResponse,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponListResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<Coupon>, pagination_meta: PaginationResponse) -> Self {
        Self {
            data,
            pagination_meta,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CouponListResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("data")?;
        let field_1 = fields.required("pagination_meta")?;
        let rest = fields.rest()?;
        Ok(Self {
            data: field_0,
            pagination_meta: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CouponListResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        out.put("pagination_meta", &self.pagination_meta)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CouponListResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponListResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
