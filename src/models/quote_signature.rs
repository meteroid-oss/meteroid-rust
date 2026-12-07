// this file is @generated
use super::signer_role::SignerRole;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuoteSignature {
    pub email: String,

    pub name: String,

    pub role: SignerRole,

    pub signed_at: chrono::DateTime<chrono::Utc>,

    pub title: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteSignature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        email: impl Into<String>,
        name: impl Into<String>,
        role: impl Into<SignerRole>,
        signed_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            role: role.into(),
            signed_at,
            title: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteSignature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("email")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("role")?;
        let field_3 = fields.required("signed_at")?;
        let field_4 = fields.optional("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            email: field_0,
            name: field_1,
            role: field_2,
            signed_at: field_3,
            title: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteSignature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("email", &self.email)?;
        out.put("name", &self.name)?;
        out.put("role", &self.role)?;
        out.put("signed_at", &self.signed_at)?;
        crate::models::codec::put_some(out, "title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteSignature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteSignature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
