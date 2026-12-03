// this file is @generated
use super::{
    custom_property_definition::CustomPropertyDefinition, pagination_response::PaginationResponse,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomPropertyDefinitionListResponse {
    pub data: Vec<CustomPropertyDefinition>,

    pub pagination_meta: PaginationResponse,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomPropertyDefinitionListResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<CustomPropertyDefinition>, pagination_meta: PaginationResponse) -> Self {
        Self {
            data,
            pagination_meta,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomPropertyDefinitionListResponse {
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

impl crate::models::codec::Encode for CustomPropertyDefinitionListResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        out.put("pagination_meta", &self.pagination_meta)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomPropertyDefinitionListResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomPropertyDefinitionListResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
