// this file is @generated

/// A boolean config value.
#[derive(Clone, Debug, PartialEq)]
pub struct BooleanConfigValue {
    pub kind: String,

    pub value: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BooleanConfigValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(value: bool) -> Self {
        Self {
            kind: "BOOLEAN".into(),
            value,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for BooleanConfigValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("kind")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            kind: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BooleanConfigValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("kind", &self.kind)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BooleanConfigValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BooleanConfigValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
