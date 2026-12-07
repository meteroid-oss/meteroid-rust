// this file is @generated
use super::custom_property_config::CustomPropertyConfig;

/// A merge patch: a field left out is unchanged, `null` clears it. The key, the entity type and
/// the type are fixed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCustomPropertyDefinition {
    /// Replaces the config whole.
    pub config: Option<Option<CustomPropertyConfig>>,

    /// The value a resource created without one gets; `null` removes it.
    pub default_value: Option<serde_json::Value>,

    /// What the property is for; `null` removes it.
    pub description: Option<Option<String>>,

    /// Where the dashboard shows it, lowest first.
    pub display_order: Option<Option<i32>>,

    /// The property's name.
    pub name: Option<Option<String>>,

    /// A resource of its type is refused without a value.
    pub required: Option<Option<bool>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateCustomPropertyDefinition {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: None,
            default_value: None,
            description: None,
            display_order: None,
            name: None,
            required: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `config`.
    #[must_use]
    pub fn config(mut self, config: impl Into<CustomPropertyConfig>) -> Self {
        self.config = Some(Some(config.into()));
        self
    }

    /// Sends `config` as `null`, clearing it.
    #[must_use]
    pub fn clear_config(mut self) -> Self {
        self.config = Some(None);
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
        self.display_order = Some(Some(display_order.into()));
        self
    }

    /// Sends `display_order` as `null`, clearing it.
    #[must_use]
    pub fn clear_display_order(mut self) -> Self {
        self.display_order = Some(None);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `required`.
    #[must_use]
    pub fn required(mut self, required: impl Into<bool>) -> Self {
        self.required = Some(Some(required.into()));
        self
    }

    /// Sends `required` as `null`, clearing it.
    #[must_use]
    pub fn clear_required(mut self) -> Self {
        self.required = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateCustomPropertyDefinition {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("config")?;
        let field_1 = fields.optional("default_value")?;
        let field_2 = fields.nullable("description")?;
        let field_3 = fields.nullable("display_order")?;
        let field_4 = fields.nullable("name")?;
        let field_5 = fields.nullable("required")?;
        let rest = fields.rest()?;
        Ok(Self {
            config: field_0,
            default_value: field_1,
            description: field_2,
            display_order: field_3,
            name: field_4,
            required: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateCustomPropertyDefinition {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "config", &self.config)?;
        crate::models::codec::put_some(out, "default_value", &self.default_value)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "display_order", &self.display_order)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "required", &self.required)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateCustomPropertyDefinition {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateCustomPropertyDefinition {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
