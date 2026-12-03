// this file is @generated

/// Token request (from POST body, application/x-www-form-urlencoded)
#[derive(Clone, Debug, PartialEq)]
pub struct TokenRequest {
    /// Client ID (if not using HTTP Basic auth)
    pub client_id: Option<Option<String>>,

    /// Client secret (if not using HTTP Basic auth)
    pub client_secret: Option<Option<String>>,

    /// Authorization code (for authorization_code grant)
    pub code: Option<Option<String>>,

    /// PKCE code verifier (for authorization_code grant with PKCE)
    pub code_verifier: Option<Option<String>>,

    /// Grant type: "authorization_code" or "refresh_token"
    pub grant_type: String,

    /// Redirect URI (for authorization_code grant, must match the one used in /authorize)
    pub redirect_uri: Option<Option<String>>,

    /// Refresh token (for refresh_token grant)
    pub refresh_token: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TokenRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(grant_type: impl Into<String>) -> Self {
        Self {
            client_id: None,
            client_secret: None,
            code: None,
            code_verifier: None,
            grant_type: grant_type.into(),
            redirect_uri: None,
            refresh_token: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `client_id`.
    #[must_use]
    pub fn client_id(mut self, client_id: impl Into<String>) -> Self {
        self.client_id = Some(Some(client_id.into()));
        self
    }

    /// Sends `client_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_client_id(mut self) -> Self {
        self.client_id = Some(None);
        self
    }

    /// Sets `client_secret`.
    #[must_use]
    pub fn client_secret(mut self, client_secret: impl Into<String>) -> Self {
        self.client_secret = Some(Some(client_secret.into()));
        self
    }

    /// Sends `client_secret` as `null`, clearing it.
    #[must_use]
    pub fn clear_client_secret(mut self) -> Self {
        self.client_secret = Some(None);
        self
    }

    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(Some(code.into()));
        self
    }

    /// Sends `code` as `null`, clearing it.
    #[must_use]
    pub fn clear_code(mut self) -> Self {
        self.code = Some(None);
        self
    }

    /// Sets `code_verifier`.
    #[must_use]
    pub fn code_verifier(mut self, code_verifier: impl Into<String>) -> Self {
        self.code_verifier = Some(Some(code_verifier.into()));
        self
    }

    /// Sends `code_verifier` as `null`, clearing it.
    #[must_use]
    pub fn clear_code_verifier(mut self) -> Self {
        self.code_verifier = Some(None);
        self
    }

    /// Sets `redirect_uri`.
    #[must_use]
    pub fn redirect_uri(mut self, redirect_uri: impl Into<String>) -> Self {
        self.redirect_uri = Some(Some(redirect_uri.into()));
        self
    }

    /// Sends `redirect_uri` as `null`, clearing it.
    #[must_use]
    pub fn clear_redirect_uri(mut self) -> Self {
        self.redirect_uri = Some(None);
        self
    }

    /// Sets `refresh_token`.
    #[must_use]
    pub fn refresh_token(mut self, refresh_token: impl Into<String>) -> Self {
        self.refresh_token = Some(Some(refresh_token.into()));
        self
    }

    /// Sends `refresh_token` as `null`, clearing it.
    #[must_use]
    pub fn clear_refresh_token(mut self) -> Self {
        self.refresh_token = Some(None);
        self
    }
}

impl crate::models::codec::Decode for TokenRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("client_id")?;
        let field_1 = fields.nullable("client_secret")?;
        let field_2 = fields.nullable("code")?;
        let field_3 = fields.nullable("code_verifier")?;
        let field_4 = fields.required("grant_type")?;
        let field_5 = fields.nullable("redirect_uri")?;
        let field_6 = fields.nullable("refresh_token")?;
        let rest = fields.rest()?;
        Ok(Self {
            client_id: field_0,
            client_secret: field_1,
            code: field_2,
            code_verifier: field_3,
            grant_type: field_4,
            redirect_uri: field_5,
            refresh_token: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TokenRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "client_id", &self.client_id)?;
        crate::models::codec::put_some(out, "client_secret", &self.client_secret)?;
        crate::models::codec::put_some(out, "code", &self.code)?;
        crate::models::codec::put_some(out, "code_verifier", &self.code_verifier)?;
        out.put("grant_type", &self.grant_type)?;
        crate::models::codec::put_some(out, "redirect_uri", &self.redirect_uri)?;
        crate::models::codec::put_some(out, "refresh_token", &self.refresh_token)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TokenRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TokenRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
