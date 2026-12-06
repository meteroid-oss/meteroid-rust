// this file is @generated

/// A new onboarding link to make; the body may be left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateOnboardingLink {
    /// Where the onboarding page links back to: an absolute http(s) URL; none when left out.
    pub redirect_url: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateOnboardingLink {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            redirect_url: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `redirect_url`.
    #[must_use]
    pub fn redirect_url(mut self, redirect_url: impl Into<String>) -> Self {
        self.redirect_url = Some(Some(redirect_url.into()));
        self
    }

    /// Sends `redirect_url` as `null`, clearing it.
    #[must_use]
    pub fn clear_redirect_url(mut self) -> Self {
        self.redirect_url = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateOnboardingLink {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("redirect_url")?;
        let rest = fields.rest()?;
        Ok(Self {
            redirect_url: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateOnboardingLink {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "redirect_url", &self.redirect_url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateOnboardingLink {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateOnboardingLink {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
