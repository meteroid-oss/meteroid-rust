// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct CreateOAuthAppRequest {
    pub name: String,

    pub redirect_uris: Vec<String>,

    pub scopes: Option<Option<Vec<String>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateOAuthAppRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>, redirect_uris: Vec<String>) -> Self {
        Self {
            name: name.into(),
            redirect_uris,
            scopes: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `scopes`.
    #[must_use]
    pub fn scopes(mut self, scopes: impl Into<Vec<String>>) -> Self {
        self.scopes = Some(Some(scopes.into()));
        self
    }

    /// Sends `scopes` as `null`, clearing it.
    #[must_use]
    pub fn clear_scopes(mut self) -> Self {
        self.scopes = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateOAuthAppRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("name")?;
        let field_1 = fields.required("redirect_uris")?;
        let field_2 = fields.nullable("scopes")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            redirect_uris: field_1,
            scopes: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateOAuthAppRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("name", &self.name)?;
        out.put("redirect_uris", &self.redirect_uris)?;
        crate::models::codec::put_some(out, "scopes", &self.scopes)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateOAuthAppRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateOAuthAppRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
