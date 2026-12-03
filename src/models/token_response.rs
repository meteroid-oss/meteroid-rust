// this file is @generated

/// Token response as per OAuth 2.0 spec
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TokenResponse {
    pub access_token: String,

    pub expires_in: i64,

    pub refresh_token: Option<String>,

    pub scope: Option<String>,

    pub token_type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TokenResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        access_token: impl Into<String>,
        expires_in: i64,
        token_type: impl Into<String>,
    ) -> Self {
        Self {
            access_token: access_token.into(),
            expires_in,
            refresh_token: None,
            scope: None,
            token_type: token_type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TokenResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("access_token")?;
        let field_1 = fields.required("expires_in")?;
        let field_2 = fields.optional("refresh_token")?;
        let field_3 = fields.optional("scope")?;
        let field_4 = fields.required("token_type")?;
        let rest = fields.rest()?;
        Ok(Self {
            access_token: field_0,
            expires_in: field_1,
            refresh_token: field_2,
            scope: field_3,
            token_type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TokenResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("access_token", &self.access_token)?;
        out.put("expires_in", &self.expires_in)?;
        crate::models::codec::put_some(out, "refresh_token", &self.refresh_token)?;
        crate::models::codec::put_some(out, "scope", &self.scope)?;
        out.put("token_type", &self.token_type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TokenResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TokenResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
