// this file is @generated

/// A structured (JSON) config value — the "metadata" case, several fields in one entitlement.
#[derive(Clone, Debug, PartialEq)]
pub struct JsonConfigValue {
    pub kind: String,

    pub value: serde_json::Value,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl JsonConfigValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(value: serde_json::Value) -> Self {
        Self {
            kind: "JSON".into(),
            value,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for JsonConfigValue {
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

impl crate::models::codec::Encode for JsonConfigValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("kind", &self.kind)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for JsonConfigValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for JsonConfigValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
