// this file is @generated
use super::resource_id::ResourceId;

/// A customer's resource: `{"id": "res_…"}` for a stored one, or its type and key value,
/// `{"type": "site", "key": "s1"}`, which a check, a snapshot or a usage report may name without
/// the resource being stored. Send `id`, or `type` and `key`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResourceName {
    /// A stored resource's id.
    pub id: Option<Option<ResourceId>>,

    /// With `type`: the resource's key value (`s1`).
    pub key: Option<Option<String>>,

    /// With `key`: the resource type's code, or its id.
    pub r#type: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ResourceName {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: None,
            key: None,
            r#type: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `id`.
    #[must_use]
    pub fn id(mut self, id: impl Into<ResourceId>) -> Self {
        self.id = Some(Some(id.into()));
        self
    }

    /// Sends `id` as `null`, clearing it.
    #[must_use]
    pub fn clear_id(mut self) -> Self {
        self.id = Some(None);
        self
    }

    /// Sets `key`.
    #[must_use]
    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(Some(key.into()));
        self
    }

    /// Sends `key` as `null`, clearing it.
    #[must_use]
    pub fn clear_key(mut self) -> Self {
        self.key = Some(None);
        self
    }

    /// Sets `type`.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<String>) -> Self {
        self.r#type = Some(Some(r#type.into()));
        self
    }

    /// Sends `type` as `null`, clearing it.
    #[must_use]
    pub fn clear_type(mut self) -> Self {
        self.r#type = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ResourceName {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("id")?;
        let field_1 = fields.nullable("key")?;
        let field_2 = fields.nullable("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            key: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ResourceName {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "id", &self.id)?;
        crate::models::codec::put_some(out, "key", &self.key)?;
        crate::models::codec::put_some(out, "type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ResourceName {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ResourceName {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
