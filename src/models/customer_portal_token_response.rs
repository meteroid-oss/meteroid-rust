// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerPortalTokenResponse {
    /// Base URL of the public REST API
    pub api_url: String,

    /// When the token expires (RFC 3339)
    pub expires_at: chrono::DateTime<chrono::Utc>,

    /// Hosted customer portal URL, token included
    pub portal_link: String,

    /// Base URL of the customer portal
    pub portal_url: String,

    /// Opaque token for portal access
    pub token: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerPortalTokenResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        api_url: impl Into<String>,
        expires_at: chrono::DateTime<chrono::Utc>,
        portal_link: impl Into<String>,
        portal_url: impl Into<String>,
        token: impl Into<String>,
    ) -> Self {
        Self {
            api_url: api_url.into(),
            expires_at,
            portal_link: portal_link.into(),
            portal_url: portal_url.into(),
            token: token.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerPortalTokenResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("api_url")?;
        let field_1 = fields.required("expires_at")?;
        let field_2 = fields.required("portal_link")?;
        let field_3 = fields.required("portal_url")?;
        let field_4 = fields.required("token")?;
        let rest = fields.rest()?;
        Ok(Self {
            api_url: field_0,
            expires_at: field_1,
            portal_link: field_2,
            portal_url: field_3,
            token: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerPortalTokenResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("api_url", &self.api_url)?;
        out.put("expires_at", &self.expires_at)?;
        out.put("portal_link", &self.portal_link)?;
        out.put("portal_url", &self.portal_url)?;
        out.put("token", &self.token)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerPortalTokenResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerPortalTokenResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
