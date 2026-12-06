// this file is @generated

/// What the change behind an `*.updated` event replaced, beside its `data`.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PreviousAttributes {
    /// The previous value of each custom property the change set, replaced or removed (`null`
    /// where it was unset).
    pub custom_properties: Option<std::collections::HashMap<String, serde_json::Value>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PreviousAttributes {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            custom_properties: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PreviousAttributes {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("custom_properties")?;
        let rest = fields.rest()?;
        Ok(Self {
            custom_properties: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PreviousAttributes {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PreviousAttributes {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PreviousAttributes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
