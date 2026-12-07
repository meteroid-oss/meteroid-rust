// this file is @generated
use super::attributed_to::AttributedTo;

/// An attribution to preview, as an update would set it.
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewAttribution {
    pub attributed_to: AttributedTo,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PreviewAttribution {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(attributed_to: impl Into<AttributedTo>) -> Self {
        Self {
            attributed_to: attributed_to.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PreviewAttribution {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("attributed_to")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributed_to: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PreviewAttribution {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("attributed_to", &self.attributed_to)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PreviewAttribution {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PreviewAttribution {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
