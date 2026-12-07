// this file is @generated
use super::resource_type_id::ResourceTypeId;

/// What a customer has several of (a site, a workspace): the keys identifying one, and the
/// attributes entitlement conditions read.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResourceType {
    /// Archived: it still resolves in checks, and takes no new resource nor row.
    pub archived: bool,

    /// When it was archived; absent when it is not.
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Each attribute with its closed list of values.
    pub attributes: std::collections::HashMap<String, Vec<String>>,

    /// Immutable: conditions name attributes as ``.<attribute>`, paths as ``=<key>`.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: ResourceTypeId,

    /// The identifying keys, the canonical one first, then its aliases.
    pub keys: Vec<String>,

    /// What one is called (`Site`).
    pub name: String,

    /// What several are called (`Sites`).
    pub plural_name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ResourceType {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        attributes: std::collections::HashMap<String, Vec<String>>,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<ResourceTypeId>,
        keys: Vec<String>,
        name: impl Into<String>,
        plural_name: impl Into<String>,
    ) -> Self {
        Self {
            archived,
            archived_at: None,
            attributes,
            code: code.into(),
            created_at,
            id: id.into(),
            keys,
            name: name.into(),
            plural_name: plural_name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ResourceType {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.optional("archived_at")?;
        let field_2 = fields.required("attributes")?;
        let field_3 = fields.required("code")?;
        let field_4 = fields.required("created_at")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.required("keys")?;
        let field_7 = fields.required("name")?;
        let field_8 = fields.required("plural_name")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            archived_at: field_1,
            attributes: field_2,
            code: field_3,
            created_at: field_4,
            id: field_5,
            keys: field_6,
            name: field_7,
            plural_name: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ResourceType {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("attributes", &self.attributes)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("keys", &self.keys)?;
        out.put("name", &self.name)?;
        out.put("plural_name", &self.plural_name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ResourceType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
