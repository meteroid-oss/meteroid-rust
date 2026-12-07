// this file is @generated
use super::resource_type::ResourceType;

/// A tenant has few types: the list is not paged.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResourceTypeList {
    /// The types, by code.
    pub data: Vec<ResourceType>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ResourceTypeList {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<ResourceType>) -> Self {
        Self {
            data,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ResourceTypeList {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("data")?;
        let rest = fields.rest()?;
        Ok(Self {
            data: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ResourceTypeList {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ResourceTypeList {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ResourceTypeList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
