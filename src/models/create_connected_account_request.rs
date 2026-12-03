// this file is @generated
use super::{country_code::CountryCode, onboarding_mode::OnboardingMode};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateConnectedAccountRequest {
    pub country: Option<Option<CountryCode>>,

    pub email: String,

    pub metadata: Option<serde_json::Value>,

    pub mode: Option<Option<OnboardingMode>>,

    pub organization_name: String,

    pub redirect_url: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateConnectedAccountRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(email: impl Into<String>, organization_name: impl Into<String>) -> Self {
        Self {
            country: None,
            email: email.into(),
            metadata: None,
            mode: None,
            organization_name: organization_name.into(),
            redirect_url: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `country`.
    #[must_use]
    pub fn country(mut self, country: impl Into<CountryCode>) -> Self {
        self.country = Some(Some(country.into()));
        self
    }

    /// Sends `country` as `null`, clearing it.
    #[must_use]
    pub fn clear_country(mut self) -> Self {
        self.country = Some(None);
        self
    }

    /// Sets `metadata`.
    #[must_use]
    pub fn metadata(mut self, metadata: impl Into<serde_json::Value>) -> Self {
        self.metadata = Some(metadata.into());
        self
    }

    /// Sets `mode`.
    #[must_use]
    pub fn mode(mut self, mode: impl Into<OnboardingMode>) -> Self {
        self.mode = Some(Some(mode.into()));
        self
    }

    /// Sends `mode` as `null`, clearing it.
    #[must_use]
    pub fn clear_mode(mut self) -> Self {
        self.mode = Some(None);
        self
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

impl crate::models::codec::Decode for CreateConnectedAccountRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("country")?;
        let field_1 = fields.required("email")?;
        let field_2 = fields.optional("metadata")?;
        let field_3 = fields.nullable("mode")?;
        let field_4 = fields.required("organization_name")?;
        let field_5 = fields.nullable("redirect_url")?;
        let rest = fields.rest()?;
        Ok(Self {
            country: field_0,
            email: field_1,
            metadata: field_2,
            mode: field_3,
            organization_name: field_4,
            redirect_url: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateConnectedAccountRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "country", &self.country)?;
        out.put("email", &self.email)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(out, "mode", &self.mode)?;
        out.put("organization_name", &self.organization_name)?;
        crate::models::codec::put_some(out, "redirect_url", &self.redirect_url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateConnectedAccountRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateConnectedAccountRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
