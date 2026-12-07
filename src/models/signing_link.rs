// this file is @generated
use super::signing_role::SigningRole;

/// A signer's own link to the quote's page.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SigningLink {
    pub email: String,

    pub name: String,

    pub role: SigningRole,

    pub url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SigningLink {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        email: impl Into<String>,
        name: impl Into<String>,
        role: impl Into<SigningRole>,
        url: impl Into<String>,
    ) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            role: role.into(),
            url: url.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SigningLink {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("email")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("role")?;
        let field_3 = fields.required("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            email: field_0,
            name: field_1,
            role: field_2,
            url: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SigningLink {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("email", &self.email)?;
        out.put("name", &self.name)?;
        out.put("role", &self.role)?;
        out.put("url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SigningLink {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SigningLink {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
