// this file is @generated
use super::resource_type_id::ResourceTypeId;

/// A resource type named by another resource.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResourceTypeRef {
    /// Its code; its id when the code cannot be read.
    pub code: String,

    /// Its id.
    pub id: ResourceTypeId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ResourceTypeRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>, id: impl Into<ResourceTypeId>) -> Self {
        Self {
            code: code.into(),
            id: id.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ResourceTypeRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("id")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            id: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ResourceTypeRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("id", &self.id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ResourceTypeRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ResourceTypeRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
