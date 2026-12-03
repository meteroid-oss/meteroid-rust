// this file is @generated
use super::o_auth_error_code::OAuthErrorCode;

/// OAuth 2.0 error response as per RFC 6749 Section 5.2
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OAuthErrorResponse {
    pub error: OAuthErrorCode,

    pub error_description: Option<String>,

    pub error_uri: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OAuthErrorResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(error: impl Into<OAuthErrorCode>) -> Self {
        Self {
            error: error.into(),
            error_description: None,
            error_uri: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OAuthErrorResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("error")?;
        let field_1 = fields.optional("error_description")?;
        let field_2 = fields.optional("error_uri")?;
        let rest = fields.rest()?;
        Ok(Self {
            error: field_0,
            error_description: field_1,
            error_uri: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OAuthErrorResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("error", &self.error)?;
        crate::models::codec::put_some(out, "error_description", &self.error_description)?;
        crate::models::codec::put_some(out, "error_uri", &self.error_uri)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OAuthErrorResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OAuthErrorResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
