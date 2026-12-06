// this file is @generated
use super::{
    custom_property_config::CustomPropertyConfig, custom_property_entity::CustomPropertyEntity,
    custom_property_type::CustomPropertyType,
};

/// A custom property to define.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCustomPropertyDefinition {
    /// What a value is checked against, beside its type; only the fields of the type are read.
    pub config: Option<CustomPropertyConfig>,

    /// The value a resource created without one gets, of the property's type.
    pub default_value: Option<serde_json::Value>,

    /// What the property is for.
    pub description: Option<Option<String>>,

    /// Where the dashboard shows it, lowest first; 0 by default.
    pub display_order: Option<i32>,

    /// The resource it applies to; immutable.
    pub entity_type: CustomPropertyEntity,

    /// Letters, digits and `_`, at most 128; immutable.
    pub key: String,

    /// The property's name, as the dashboard shows it.
    pub name: String,

    /// A resource of its type is refused without a value; `false` by default.
    pub required: Option<bool>,

    /// What its value is; immutable.
    pub r#type: CustomPropertyType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCustomPropertyDefinition {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        entity_type: impl Into<CustomPropertyEntity>,
        key: impl Into<String>,
        name: impl Into<String>,
        r#type: impl Into<CustomPropertyType>,
    ) -> Self {
        Self {
            config: None,
            default_value: None,
            description: None,
            display_order: None,
            entity_type: entity_type.into(),
            key: key.into(),
            name: name.into(),
            required: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `config`.
    #[must_use]
    pub fn config(mut self, config: impl Into<CustomPropertyConfig>) -> Self {
        self.config = Some(config.into());
        self
    }

    /// Sets `default_value`.
    #[must_use]
    pub fn default_value(mut self, default_value: impl Into<serde_json::Value>) -> Self {
        self.default_value = Some(default_value.into());
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `display_order`.
    #[must_use]
    pub fn display_order(mut self, display_order: impl Into<i32>) -> Self {
        self.display_order = Some(display_order.into());
        self
    }

    /// Sets `required`.
    #[must_use]
    pub fn required(mut self, required: impl Into<bool>) -> Self {
        self.required = Some(required.into());
        self
    }
}

impl crate::models::codec::Decode for CreateCustomPropertyDefinition {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("config")?;
        let field_1 = fields.optional("default_value")?;
        let field_2 = fields.nullable("description")?;
        let field_3 = fields.optional("display_order")?;
        let field_4 = fields.required("entity_type")?;
        let field_5 = fields.required("key")?;
        let field_6 = fields.required("name")?;
        let field_7 = fields.optional("required")?;
        let field_8 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            config: field_0,
            default_value: field_1,
            description: field_2,
            display_order: field_3,
            entity_type: field_4,
            key: field_5,
            name: field_6,
            required: field_7,
            r#type: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCustomPropertyDefinition {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "config", &self.config)?;
        crate::models::codec::put_some(out, "default_value", &self.default_value)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "display_order", &self.display_order)?;
        out.put("entity_type", &self.entity_type)?;
        out.put("key", &self.key)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "required", &self.required)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCustomPropertyDefinition {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCustomPropertyDefinition {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
