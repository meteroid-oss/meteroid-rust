// this file is @generated

/// An OAuth app to create.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateOAuthApp {
    /// Shown on the consent screen; required, not blank.
    pub name: Option<Option<String>>,

    /// Where the authorization endpoint may send the code back, matched exactly; one at least.
    pub redirect_uris: Option<Vec<String>>,

    /// The scopes the app may be granted; `connect:full` when left out.
    pub scopes: Option<Option<Vec<String>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateOAuthApp {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            name: None,
            redirect_uris: None,
            scopes: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `redirect_uris`.
    #[must_use]
    pub fn redirect_uris(mut self, redirect_uris: impl Into<Vec<String>>) -> Self {
        self.redirect_uris = Some(redirect_uris.into());
        self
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

impl crate::models::codec::Decode for CreateOAuthApp {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("name")?;
        let field_1 = fields.optional("redirect_uris")?;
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

impl crate::models::codec::Encode for CreateOAuthApp {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "redirect_uris", &self.redirect_uris)?;
        crate::models::codec::put_some(out, "scopes", &self.scopes)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateOAuthApp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateOAuthApp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
