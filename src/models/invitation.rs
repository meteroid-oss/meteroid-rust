// this file is @generated
use super::country_code::CountryCode;

/// Who was invited to onboard an express account, as the platform created it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Invitation {
    /// The organization's country, ISO 3166-1 alpha-2.
    pub country: Option<CountryCode>,

    /// Who is invited to onboard.
    pub email: String,

    /// The organization onboarding creates.
    pub organization_name: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Invitation {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            country: None,
            email: email.into(),
            organization_name: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Invitation {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("country")?;
        let field_1 = fields.required("email")?;
        let field_2 = fields.optional("organization_name")?;
        let rest = fields.rest()?;
        Ok(Self {
            country: field_0,
            email: field_1,
            organization_name: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Invitation {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("country", &self.country)?;
        out.put("email", &self.email)?;
        out.put("organization_name", &self.organization_name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Invitation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Invitation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
