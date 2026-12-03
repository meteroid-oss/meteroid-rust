// this file is @generated

/// Result of rotating a client secret
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RotatedSecret {
    pub client_secret: String,

    pub client_secret_hint: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RotatedSecret {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(client_secret: impl Into<String>, client_secret_hint: impl Into<String>) -> Self {
        Self {
            client_secret: client_secret.into(),
            client_secret_hint: client_secret_hint.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RotatedSecret {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("client_secret")?;
        let field_1 = fields.required("client_secret_hint")?;
        let rest = fields.rest()?;
        Ok(Self {
            client_secret: field_0,
            client_secret_hint: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RotatedSecret {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("client_secret", &self.client_secret)?;
        out.put("client_secret_hint", &self.client_secret_hint)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RotatedSecret {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RotatedSecret {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
