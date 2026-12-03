// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct CreateOnboardingLinkRequest {
    pub redirect_url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateOnboardingLinkRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(redirect_url: impl Into<String>) -> Self {
        Self {
            redirect_url: redirect_url.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreateOnboardingLinkRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("redirect_url")?;
        let rest = fields.rest()?;
        Ok(Self {
            redirect_url: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateOnboardingLinkRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("redirect_url", &self.redirect_url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateOnboardingLinkRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateOnboardingLinkRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
