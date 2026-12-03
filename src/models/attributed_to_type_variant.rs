// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct AttributedToTypeVariant {
    pub kind: String,

    pub property: Option<String>,

    pub type_id: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AttributedToTypeVariant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(type_id: impl Into<String>) -> Self {
        Self {
            kind: "type".into(),
            property: None,
            type_id: type_id.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `property`.
    #[must_use]
    pub fn property(mut self, property: impl Into<String>) -> Self {
        self.property = Some(property.into());
        self
    }
}

impl crate::models::codec::Decode for AttributedToTypeVariant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("kind")?;
        let field_1 = fields.optional("property")?;
        let field_2 = fields.required("type_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            kind: field_0,
            property: field_1,
            type_id: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AttributedToTypeVariant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "property", &self.property)?;
        out.put("type_id", &self.type_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AttributedToTypeVariant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AttributedToTypeVariant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
