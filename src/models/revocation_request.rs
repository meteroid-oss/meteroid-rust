// this file is @generated

/// Token revocation request
#[derive(Clone, Debug, PartialEq)]
pub struct RevocationRequest {
    /// The token to revoke
    pub token: String,

    /// Optional hint about the token type (access_token or refresh_token)
    pub token_type_hint: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RevocationRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            token_type_hint: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `token_type_hint`.
    #[must_use]
    pub fn token_type_hint(mut self, token_type_hint: impl Into<String>) -> Self {
        self.token_type_hint = Some(Some(token_type_hint.into()));
        self
    }

    /// Sends `token_type_hint` as `null`, clearing it.
    #[must_use]
    pub fn clear_token_type_hint(mut self) -> Self {
        self.token_type_hint = Some(None);
        self
    }
}

impl crate::models::codec::Decode for RevocationRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("token")?;
        let field_1 = fields.nullable("token_type_hint")?;
        let rest = fields.rest()?;
        Ok(Self {
            token: field_0,
            token_type_hint: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RevocationRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("token", &self.token)?;
        crate::models::codec::put_some(out, "token_type_hint", &self.token_type_hint)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RevocationRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RevocationRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
