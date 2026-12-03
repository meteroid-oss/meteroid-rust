// this file is @generated
use super::{o_auth_app_id::OAuthAppId, organization_id::OrganizationId};

/// An OAuth application registered by a platform
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OAuthApp {
    pub client_id: String,

    pub client_secret_hint: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: OAuthAppId,

    pub is_active: bool,

    pub name: String,

    pub organization_id: OrganizationId,

    pub redirect_uris: Vec<String>,

    pub scopes: Vec<String>,

    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OAuthApp {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        client_id: impl Into<String>,
        client_secret_hint: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<OAuthAppId>,
        is_active: bool,
        name: impl Into<String>,
        organization_id: impl Into<OrganizationId>,
        redirect_uris: Vec<String>,
        scopes: Vec<String>,
    ) -> Self {
        Self {
            client_id: client_id.into(),
            client_secret_hint: client_secret_hint.into(),
            created_at,
            id: id.into(),
            is_active,
            name: name.into(),
            organization_id: organization_id.into(),
            redirect_uris,
            scopes,
            updated_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OAuthApp {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("client_id")?;
        let field_1 = fields.required("client_secret_hint")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("is_active")?;
        let field_5 = fields.required("name")?;
        let field_6 = fields.required("organization_id")?;
        let field_7 = fields.required("redirect_uris")?;
        let field_8 = fields.required("scopes")?;
        let field_9 = fields.optional("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            client_id: field_0,
            client_secret_hint: field_1,
            created_at: field_2,
            id: field_3,
            is_active: field_4,
            name: field_5,
            organization_id: field_6,
            redirect_uris: field_7,
            scopes: field_8,
            updated_at: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OAuthApp {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("client_id", &self.client_id)?;
        out.put("client_secret_hint", &self.client_secret_hint)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("is_active", &self.is_active)?;
        out.put("name", &self.name)?;
        out.put("organization_id", &self.organization_id)?;
        out.put("redirect_uris", &self.redirect_uris)?;
        out.put("scopes", &self.scopes)?;
        crate::models::codec::put_some(out, "updated_at", &self.updated_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OAuthApp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OAuthApp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
