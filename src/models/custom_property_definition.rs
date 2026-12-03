// this file is @generated
use super::{
    custom_property_definition_id::CustomPropertyDefinitionId,
    custom_property_entity_type::CustomPropertyEntityType,
    custom_property_type::CustomPropertyType, property_config::PropertyConfig,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomPropertyDefinition {
    pub archived: bool,

    pub config: PropertyConfig,

    pub default_value: Option<serde_json::Value>,

    pub description: Option<String>,

    pub display_order: i32,

    pub entity_type: CustomPropertyEntityType,

    pub id: CustomPropertyDefinitionId,

    pub key: String,

    pub name: String,

    pub property_type: CustomPropertyType,

    pub required: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomPropertyDefinition {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        config: PropertyConfig,
        display_order: i32,
        entity_type: impl Into<CustomPropertyEntityType>,
        id: impl Into<CustomPropertyDefinitionId>,
        key: impl Into<String>,
        name: impl Into<String>,
        property_type: impl Into<CustomPropertyType>,
        required: bool,
    ) -> Self {
        Self {
            archived,
            config,
            default_value: None,
            description: None,
            display_order,
            entity_type: entity_type.into(),
            id: id.into(),
            key: key.into(),
            name: name.into(),
            property_type: property_type.into(),
            required,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomPropertyDefinition {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("config")?;
        let field_2 = fields.optional("default_value")?;
        let field_3 = fields.optional("description")?;
        let field_4 = fields.required("display_order")?;
        let field_5 = fields.required("entity_type")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("key")?;
        let field_8 = fields.required("name")?;
        let field_9 = fields.required("property_type")?;
        let field_10 = fields.required("required")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            config: field_1,
            default_value: field_2,
            description: field_3,
            display_order: field_4,
            entity_type: field_5,
            id: field_6,
            key: field_7,
            name: field_8,
            property_type: field_9,
            required: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomPropertyDefinition {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("config", &self.config)?;
        crate::models::codec::put_some(out, "default_value", &self.default_value)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("display_order", &self.display_order)?;
        out.put("entity_type", &self.entity_type)?;
        out.put("id", &self.id)?;
        out.put("key", &self.key)?;
        out.put("name", &self.name)?;
        out.put("property_type", &self.property_type)?;
        out.put("required", &self.required)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomPropertyDefinition {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomPropertyDefinition {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
