// this file is @generated
use super::customer_portal_scope::CustomerPortalScope;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomerPortalTokenRequest {
    /// Attributes of that resource the token asserts, e.g. `{"site.environment": "staging"}`.
    pub attributes: Option<Option<std::collections::HashMap<String, String>>>,

    /// Token lifetime in seconds. Defaults to 86400 (24 hours).
    /// Must be between 60 and 2592000 (30 days).
    pub expires_in_seconds: Option<Option<i32>>,

    /// The one resource the token's entitlement checks are for, by one of its type's keys, e.g.
    /// `{"site_id": "s1"}`. The client API refuses any other; without it, the customer only.
    pub resources: Option<Option<std::collections::HashMap<String, String>>>,

    /// Scopes granted to the token. Defaults to `["read", "manage"]`.
    /// Use `["read"]` for tokens that only read billing state, e.g. to gate features in a browser.
    pub scopes: Option<Option<Vec<CustomerPortalScope>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerPortalTokenRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            attributes: None,
            expires_in_seconds: None,
            resources: None,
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
        self.attributes = Some(Some(attributes.into()));
        self
    }

    /// Sends `attributes` as `null`, clearing it.
    #[must_use]
    pub fn clear_attributes(mut self) -> Self {
        self.attributes = Some(None);
        self
    }

    /// Sets `expires_in_seconds`.
    #[must_use]
    pub fn expires_in_seconds(mut self, expires_in_seconds: impl Into<i32>) -> Self {
        self.expires_in_seconds = Some(Some(expires_in_seconds.into()));
        self
    }

    /// Sends `expires_in_seconds` as `null`, clearing it.
    #[must_use]
    pub fn clear_expires_in_seconds(mut self) -> Self {
        self.expires_in_seconds = Some(None);
        self
    }

    /// Sets `resources`.
    #[must_use]
    pub fn resources(
        mut self,
        resources: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.resources = Some(Some(resources.into()));
        self
    }

    /// Sends `resources` as `null`, clearing it.
    #[must_use]
    pub fn clear_resources(mut self) -> Self {
        self.resources = Some(None);
        self
    }

    /// Sets `scopes`.
    #[must_use]
    pub fn scopes(mut self, scopes: impl Into<Vec<CustomerPortalScope>>) -> Self {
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

impl crate::models::codec::Decode for CustomerPortalTokenRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("attributes")?;
        let field_1 = fields.nullable("expires_in_seconds")?;
        let field_2 = fields.nullable("resources")?;
        let field_3 = fields.nullable("scopes")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes: field_0,
            expires_in_seconds: field_1,
            resources: field_2,
            scopes: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerPortalTokenRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "attributes", &self.attributes)?;
        crate::models::codec::put_some(out, "expires_in_seconds", &self.expires_in_seconds)?;
        crate::models::codec::put_some(out, "resources", &self.resources)?;
        crate::models::codec::put_some(out, "scopes", &self.scopes)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerPortalTokenRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerPortalTokenRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
