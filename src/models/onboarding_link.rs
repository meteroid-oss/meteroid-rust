// this file is @generated

/// A one-time link the account's owner onboards with, until it expires or a newer one is made.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OnboardingLink {
    /// It stops working then, or earlier once used or replaced by a newer link.
    pub expires_at: chrono::DateTime<chrono::Utc>,

    /// The onboarding page, a bearer credential: send it to the account's owner only.
    pub url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OnboardingLink {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(expires_at: chrono::DateTime<chrono::Utc>, url: impl Into<String>) -> Self {
        Self {
            expires_at,
            url: url.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OnboardingLink {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("expires_at")?;
        let field_1 = fields.required("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            expires_at: field_0,
            url: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OnboardingLink {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("expires_at", &self.expires_at)?;
        out.put("url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OnboardingLink {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OnboardingLink {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
