// this file is @generated

/// A choice of a `single_select` or `multi_select` property.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomPropertyOption {
    /// Shown in place of the value.
    pub label: Option<String>,

    /// The value a resource holds when it is chosen.
    pub value: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomPropertyOption {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            label: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl crate::models::codec::Decode for CustomPropertyOption {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("label")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            label: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomPropertyOption {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "label", &self.label)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomPropertyOption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomPropertyOption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
