// this file is @generated

/// Token introspection response as per RFC 7662
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TokenIntrospectionResponse {
    pub active: bool,

    pub client_id: Option<String>,

    pub exp: Option<i64>,

    pub iat: Option<i64>,

    pub scope: Option<String>,

    pub sub: Option<String>,

    pub token_type: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TokenIntrospectionResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(active: bool) -> Self {
        Self {
            active,
            client_id: None,
            exp: None,
            iat: None,
            scope: None,
            sub: None,
            token_type: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TokenIntrospectionResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("active")?;
        let field_1 = fields.optional("client_id")?;
        let field_2 = fields.optional("exp")?;
        let field_3 = fields.optional("iat")?;
        let field_4 = fields.optional("scope")?;
        let field_5 = fields.optional("sub")?;
        let field_6 = fields.optional("token_type")?;
        let rest = fields.rest()?;
        Ok(Self {
            active: field_0,
            client_id: field_1,
            exp: field_2,
            iat: field_3,
            scope: field_4,
            sub: field_5,
            token_type: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TokenIntrospectionResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("active", &self.active)?;
        crate::models::codec::put_some(out, "client_id", &self.client_id)?;
        crate::models::codec::put_some(out, "exp", &self.exp)?;
        crate::models::codec::put_some(out, "iat", &self.iat)?;
        crate::models::codec::put_some(out, "scope", &self.scope)?;
        crate::models::codec::put_some(out, "sub", &self.sub)?;
        crate::models::codec::put_some(out, "token_type", &self.token_type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TokenIntrospectionResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TokenIntrospectionResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
