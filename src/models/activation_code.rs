// this file is @generated

/// A license's activation code, a credential: the installation activates the license with it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ActivationCode {
    /// Online: the one-time code the customer enters in their installation. Ephemeral: the
    /// reusable code.
    pub activation_code: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ActivationCode {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(activation_code: impl Into<String>) -> Self {
        Self {
            activation_code: activation_code.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ActivationCode {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("activation_code")?;
        let rest = fields.rest()?;
        Ok(Self {
            activation_code: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ActivationCode {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("activation_code", &self.activation_code)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ActivationCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ActivationCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
