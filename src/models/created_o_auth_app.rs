// this file is @generated
use super::o_auth_app_id::OAuthAppId;

/// The app created, with its client secret: shown once, never read again (rotate it for
/// another).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreatedOAuthApp {
    /// An inactive app cannot be authorized.
    pub active: bool,

    /// The OAuth `client_id` the app's client authenticates with.
    pub client_id: String,

    /// The secret's last characters, to tell which one a client holds.
    pub client_secret_hint: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: OAuthAppId,

    pub name: String,

    /// Where the authorization endpoint may send the code back, matched exactly.
    pub redirect_uris: Vec<String>,

    /// The scopes the app may be granted (`connect:full`, `billing:read`…), OAuth's own names.
    pub scopes: Vec<String>,

    /// Null: never changed since its creation.
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The OAuth `client_secret`, a bearer credential: keep it secret.
    pub client_secret: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreatedOAuthApp {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        active: bool,
        client_id: impl Into<String>,
        client_secret_hint: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<OAuthAppId>,
        name: impl Into<String>,
        redirect_uris: Vec<String>,
        scopes: Vec<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        Self {
            active,
            client_id: client_id.into(),
            client_secret_hint: client_secret_hint.into(),
            created_at,
            id: id.into(),
            name: name.into(),
            redirect_uris,
            scopes,
            updated_at: None,
            client_secret: client_secret.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreatedOAuthApp {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("active")?;
        let field_1 = fields.required("client_id")?;
        let field_2 = fields.required("client_secret_hint")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.required("name")?;
        let field_6 = fields.required("redirect_uris")?;
        let field_7 = fields.required("scopes")?;
        let field_8 = fields.optional("updated_at")?;
        let field_9 = fields.required("client_secret")?;
        let rest = fields.rest()?;
        Ok(Self {
            active: field_0,
            client_id: field_1,
            client_secret_hint: field_2,
            created_at: field_3,
            id: field_4,
            name: field_5,
            redirect_uris: field_6,
            scopes: field_7,
            updated_at: field_8,
            client_secret: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreatedOAuthApp {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("active", &self.active)?;
        out.put("client_id", &self.client_id)?;
        out.put("client_secret_hint", &self.client_secret_hint)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("redirect_uris", &self.redirect_uris)?;
        out.put("scopes", &self.scopes)?;
        out.put("updated_at", &self.updated_at)?;
        out.put("client_secret", &self.client_secret)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreatedOAuthApp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreatedOAuthApp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
