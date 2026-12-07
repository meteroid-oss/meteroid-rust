// this file is @generated
use super::custom_property_definition::CustomPropertyDefinition;

/// A page of `CustomPropertyDefinition` items, by cursor: pass `next_cursor` as `after` for the next.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomPropertyDefinitionList {
    /// The items of the page, in the list's order.
    pub data: Vec<CustomPropertyDefinition>,

    /// Whether another page follows: `next_cursor` is set when it does.
    pub has_more: bool,

    /// Pass it as `after` for the next page; null on the last.
    pub next_cursor: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomPropertyDefinitionList {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<CustomPropertyDefinition>, has_more: bool) -> Self {
        Self {
            data,
            has_more,
            next_cursor: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomPropertyDefinitionList {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("data")?;
        let field_1 = fields.required("has_more")?;
        let field_2 = fields.optional("next_cursor")?;
        let rest = fields.rest()?;
        Ok(Self {
            data: field_0,
            has_more: field_1,
            next_cursor: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomPropertyDefinitionList {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        out.put("has_more", &self.has_more)?;
        out.put("next_cursor", &self.next_cursor)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomPropertyDefinitionList {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomPropertyDefinitionList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
