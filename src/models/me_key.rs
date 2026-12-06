// this file is @generated
use super::{api_token_id::ApiTokenId, me_key_kind::MeKeyKind};

/// The API key of the request, never its secret.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeKey {
    /// When the API key was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: ApiTokenId,

    pub kind: MeKeyKind,

    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeKey {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<ApiTokenId>,
        kind: impl Into<MeKeyKind>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            created_at,
            id: id.into(),
            kind: kind.into(),
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MeKey {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.required("kind")?;
        let field_3 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            id: field_1,
            kind: field_2,
            name: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MeKey {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("kind", &self.kind)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
