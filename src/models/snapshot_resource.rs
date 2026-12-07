// this file is @generated
use super::resource_id::ResourceId;

/// The resource a snapshot is for.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SnapshotResource {
    /// A stored resource's id; absent for one named ad hoc.
    pub id: Option<ResourceId>,

    /// The key value named.
    pub key: String,

    /// The type's code.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SnapshotResource {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(key: impl Into<String>, r#type: impl Into<String>) -> Self {
        Self {
            id: None,
            key: key.into(),
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SnapshotResource {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("id")?;
        let field_1 = fields.required("key")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            key: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SnapshotResource {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "id", &self.id)?;
        out.put("key", &self.key)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SnapshotResource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SnapshotResource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
