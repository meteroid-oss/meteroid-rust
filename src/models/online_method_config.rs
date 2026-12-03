// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct OnlineMethodConfig {
    pub enabled: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OnlineMethodConfig {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OnlineMethodConfig {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("enabled")?;
        let rest = fields.rest()?;
        Ok(Self {
            enabled: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OnlineMethodConfig {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("enabled", &self.enabled)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OnlineMethodConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OnlineMethodConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
