// this file is @generated
use super::o_auth_app::OAuthApp;

/// Result of creating an OAuth app (includes the plain-text secret)
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OAuthAppWithSecret {
    pub app: OAuthApp,

    pub client_secret: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OAuthAppWithSecret {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(app: OAuthApp, client_secret: impl Into<String>) -> Self {
        Self {
            app,
            client_secret: client_secret.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OAuthAppWithSecret {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("app")?;
        let field_1 = fields.required("client_secret")?;
        let rest = fields.rest()?;
        Ok(Self {
            app: field_0,
            client_secret: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OAuthAppWithSecret {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("app", &self.app)?;
        out.put("client_secret", &self.client_secret)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OAuthAppWithSecret {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OAuthAppWithSecret {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
