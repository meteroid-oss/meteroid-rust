// this file is @generated
use super::{price_component_id::PriceComponentId, price_entry::PriceEntry};

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentOverride {
    pub component_id: PriceComponentId,

    pub name: String,

    pub price_entry: PriceEntry,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ComponentOverride {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        component_id: impl Into<PriceComponentId>,
        name: impl Into<String>,
        price_entry: impl Into<PriceEntry>,
    ) -> Self {
        Self {
            component_id: component_id.into(),
            name: name.into(),
            price_entry: price_entry.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ComponentOverride {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("component_id")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("price_entry")?;
        let rest = fields.rest()?;
        Ok(Self {
            component_id: field_0,
            name: field_1,
            price_entry: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ComponentOverride {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("component_id", &self.component_id)?;
        out.put("name", &self.name)?;
        out.put("price_entry", &self.price_entry)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ComponentOverride {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ComponentOverride {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
