// this file is @generated

/// The secret deliveries are signed with.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WebhookSecret {
    /// `whsec_` and the base64 of 24 random bytes. A Standard Webhooks library takes the whole
    /// string; by hand, the HMAC-SHA256 key is the decoded part after `whsec_` (see the Webhooks
    /// tag). Keep it secret: anyone holding it can sign a delivery.
    pub secret: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WebhookSecret {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(secret: impl Into<String>) -> Self {
        Self {
            secret: secret.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WebhookSecret {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("secret")?;
        let rest = fields.rest()?;
        Ok(Self {
            secret: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WebhookSecret {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("secret", &self.secret)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WebhookSecret {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WebhookSecret {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
