// this file is @generated
use super::license_signing_key_status::LicenseSigningKeyStatus;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LicenseSigningKey {
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The key id, the `kid` header of the licenses it signs.
    pub kid: String,

    /// Ed25519 public key, PEM-encoded.
    pub public_key_pem: String,

    pub retired_at: Option<chrono::DateTime<chrono::Utc>>,

    pub status: LicenseSigningKeyStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LicenseSigningKey {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        kid: impl Into<String>,
        public_key_pem: impl Into<String>,
        status: impl Into<LicenseSigningKeyStatus>,
    ) -> Self {
        Self {
            created_at,
            kid: kid.into(),
            public_key_pem: public_key_pem.into(),
            retired_at: None,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LicenseSigningKey {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("kid")?;
        let field_2 = fields.required("public_key_pem")?;
        let field_3 = fields.optional("retired_at")?;
        let field_4 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            kid: field_1,
            public_key_pem: field_2,
            retired_at: field_3,
            status: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LicenseSigningKey {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("kid", &self.kid)?;
        out.put("public_key_pem", &self.public_key_pem)?;
        crate::models::codec::put_some(out, "retired_at", &self.retired_at)?;
        out.put("status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LicenseSigningKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LicenseSigningKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
