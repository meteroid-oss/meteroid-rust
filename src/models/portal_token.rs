// this file is @generated

/// A token opening the customer portal. A call may return the token of an earlier one with the
/// same scopes, with up to 10% less lifetime: rely on `expires_at`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PortalToken {
    /// The base URL of the API a browser calls with the token.
    pub api_url: String,

    /// When the token stops being accepted.
    pub expires_at: chrono::DateTime<chrono::Utc>,

    /// The bearer token the portal and the client API (`api_url`) take.
    pub token: String,

    /// The hosted portal, the token included.
    pub url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PortalToken {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        api_url: impl Into<String>,
        expires_at: chrono::DateTime<chrono::Utc>,
        token: impl Into<String>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            api_url: api_url.into(),
            expires_at,
            token: token.into(),
            url: url.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PortalToken {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("api_url")?;
        let field_1 = fields.required("expires_at")?;
        let field_2 = fields.required("token")?;
        let field_3 = fields.required("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            api_url: field_0,
            expires_at: field_1,
            token: field_2,
            url: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PortalToken {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("api_url", &self.api_url)?;
        out.put("expires_at", &self.expires_at)?;
        out.put("token", &self.token)?;
        out.put("url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PortalToken {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PortalToken {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
