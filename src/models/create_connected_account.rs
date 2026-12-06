// this file is @generated
use super::{country_code::CountryCode, onboarding_mode::OnboardingMode};

/// An express account to create, pending until its owner onboards.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateConnectedAccount {
    /// The organization's country, ISO 3166-1 alpha-2.
    pub country: Option<Option<CountryCode>>,

    /// Who is invited to onboard; a platform has one pending account per email.
    pub email: Option<Option<String>>,

    /// A JSON object of the platform's own, read back on the account.
    pub metadata: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// `express` (the platform's API key acts for it) when left out, or `full` (its owner also
    /// signs in).
    pub mode: Option<Option<OnboardingMode>>,

    /// The organization onboarding creates.
    pub organization_name: Option<Option<String>>,

    /// Where the onboarding page links back to: an absolute http(s) URL.
    pub redirect_url: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateConnectedAccount {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            country: None,
            email: None,
            metadata: None,
            mode: None,
            organization_name: None,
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

    /// Sets `email`.
    #[must_use]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(Some(email.into()));
        self
    }

    /// Sends `email` as `null`, clearing it.
    #[must_use]
    pub fn clear_email(mut self) -> Self {
        self.email = Some(None);
        self
    }

    /// Sets `metadata`.
    #[must_use]
    pub fn metadata(
        mut self,
        metadata: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.metadata = Some(Some(metadata.into()));
        self
    }

    /// Sends `metadata` as `null`, clearing it.
    #[must_use]
    pub fn clear_metadata(mut self) -> Self {
        self.metadata = Some(None);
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

    /// Sets `organization_name`.
    #[must_use]
    pub fn organization_name(mut self, organization_name: impl Into<String>) -> Self {
        self.organization_name = Some(Some(organization_name.into()));
        self
    }

    /// Sends `organization_name` as `null`, clearing it.
    #[must_use]
    pub fn clear_organization_name(mut self) -> Self {
        self.organization_name = Some(None);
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

impl crate::models::codec::Decode for CreateConnectedAccount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("country")?;
        let field_1 = fields.nullable("email")?;
        let field_2 = fields.nullable("metadata")?;
        let field_3 = fields.nullable("mode")?;
        let field_4 = fields.nullable("organization_name")?;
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

impl crate::models::codec::Encode for CreateConnectedAccount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "country", &self.country)?;
        crate::models::codec::put_some(out, "email", &self.email)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(out, "mode", &self.mode)?;
        crate::models::codec::put_some(out, "organization_name", &self.organization_name)?;
        crate::models::codec::put_some(out, "redirect_url", &self.redirect_url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateConnectedAccount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateConnectedAccount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
