// this file is @generated
use super::{resource_id::ResourceId, resource_type_ref::ResourceTypeRef};

/// One of what a customer has several of (a site, a workspace), stored with its key, name and
/// attributes.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Resource {
    /// An archived resource still resolves in checks.
    pub archived: bool,

    /// `{"<attribute>": "<value>"}`, without the type's code; they win over asserted ones.
    pub attributes: std::collections::HashMap<String, String>,

    pub id: ResourceId,

    /// The value of the type's keys (`s1`).
    pub key: String,

    pub name: Option<String>,

    pub r#type: ResourceTypeRef,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Resource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        attributes: std::collections::HashMap<String, String>,
        id: impl Into<ResourceId>,
        key: impl Into<String>,
        r#type: ResourceTypeRef,
    ) -> Self {
        Self {
            archived,
            attributes,
            id: id.into(),
            key: key.into(),
            name: None,
            r#type,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Resource {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("attributes")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("key")?;
        let field_4 = fields.optional("name")?;
        let field_5 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            attributes: field_1,
            id: field_2,
            key: field_3,
            name: field_4,
            r#type: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Resource {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("attributes", &self.attributes)?;
        out.put("id", &self.id)?;
        out.put("key", &self.key)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Resource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Resource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
