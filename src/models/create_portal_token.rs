// this file is @generated
use super::{portal_scope::PortalScope, resource_name::ResourceName};

/// The token asked for; the body may be left out (a day, every scope).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatePortalToken {
    /// The attributes it may assert, `{"site.environment": "staging"}`.
    pub attributes: Option<std::collections::HashMap<String, String>>,

    /// Lifetime in seconds, 60 to 2592000 (30 days); a day by default.
    pub expires_in: Option<Option<i32>>,

    /// The one resource a browser holding the token may check and read the entitlements of
    /// (`{"id": …}` or `{"type": …, "key": …}`); without it, the customer only.
    pub resource: Option<Option<ResourceName>>,

    /// Every scope by default; `["read"]` for a token that only reads, e.g. to gate features in
    /// a browser.
    pub scopes: Option<Option<Vec<PortalScope>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreatePortalToken {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            attributes: None,
            expires_in: None,
            resource: None,
            scopes: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `attributes`.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = Some(attributes.into());
        self
    }

    /// Sets `expires_in`.
    #[must_use]
    pub fn expires_in(mut self, expires_in: impl Into<i32>) -> Self {
        self.expires_in = Some(Some(expires_in.into()));
        self
    }

    /// Sends `expires_in` as `null`, clearing it.
    #[must_use]
    pub fn clear_expires_in(mut self) -> Self {
        self.expires_in = Some(None);
        self
    }

    /// Sets `resource`.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<ResourceName>) -> Self {
        self.resource = Some(Some(resource.into()));
        self
    }

    /// Sends `resource` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource(mut self) -> Self {
        self.resource = Some(None);
        self
    }

    /// Sets `scopes`.
    #[must_use]
    pub fn scopes(mut self, scopes: impl Into<Vec<PortalScope>>) -> Self {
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

impl crate::models::codec::Decode for CreatePortalToken {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("attributes")?;
        let field_1 = fields.nullable("expires_in")?;
        let field_2 = fields.nullable("resource")?;
        let field_3 = fields.nullable("scopes")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes: field_0,
            expires_in: field_1,
            resource: field_2,
            scopes: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreatePortalToken {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "attributes", &self.attributes)?;
        crate::models::codec::put_some(out, "expires_in", &self.expires_in)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "scopes", &self.scopes)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreatePortalToken {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreatePortalToken {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
