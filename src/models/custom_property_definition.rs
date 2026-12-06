// this file is @generated
use super::{
    custom_property_config::CustomPropertyConfig,
    custom_property_definition_id::CustomPropertyDefinitionId,
    custom_property_entity::CustomPropertyEntity, custom_property_type::CustomPropertyType,
};

/// A custom property: the key a resource's `custom_properties` holds its value under, and what
/// that value may be.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomPropertyDefinition {
    /// Archived: no longer checked on writes; the values held are kept.
    pub archived: bool,

    /// When it was archived; absent on a live definition.
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// What a value is checked against, beside its type.
    pub config: CustomPropertyConfig,

    /// When it was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The value a resource created without one gets.
    pub default_value: Option<serde_json::Value>,

    /// What the property is for.
    pub description: Option<String>,

    /// Where the dashboard shows it, lowest first.
    pub display_order: i32,

    /// The resource it applies to; immutable.
    pub entity_type: CustomPropertyEntity,

    /// The definition's id.
    pub id: CustomPropertyDefinitionId,

    /// Unique among the live definitions of its entity type, immutable.
    pub key: String,

    /// The property's name, as the dashboard shows it.
    pub name: String,

    /// A resource of its type is refused without a value.
    pub required: bool,

    /// Immutable.
    pub r#type: CustomPropertyType,

    /// When it last changed; absent when it never did.
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomPropertyDefinition {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        config: CustomPropertyConfig,
        created_at: chrono::DateTime<chrono::Utc>,
        display_order: i32,
        entity_type: impl Into<CustomPropertyEntity>,
        id: impl Into<CustomPropertyDefinitionId>,
        key: impl Into<String>,
        name: impl Into<String>,
        required: bool,
        r#type: impl Into<CustomPropertyType>,
    ) -> Self {
        Self {
            archived,
            archived_at: None,
            config,
            created_at,
            default_value: None,
            description: None,
            display_order,
            entity_type: entity_type.into(),
            id: id.into(),
            key: key.into(),
            name: name.into(),
            required,
            r#type: r#type.into(),
            updated_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomPropertyDefinition {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.optional("archived_at")?;
        let field_2 = fields.required("config")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.optional("default_value")?;
        let field_5 = fields.optional("description")?;
        let field_6 = fields.required("display_order")?;
        let field_7 = fields.required("entity_type")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("key")?;
        let field_10 = fields.required("name")?;
        let field_11 = fields.required("required")?;
        let field_12 = fields.required("type")?;
        let field_13 = fields.optional("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            archived_at: field_1,
            config: field_2,
            created_at: field_3,
            default_value: field_4,
            description: field_5,
            display_order: field_6,
            entity_type: field_7,
            id: field_8,
            key: field_9,
            name: field_10,
            required: field_11,
            r#type: field_12,
            updated_at: field_13,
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
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("config", &self.config)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "default_value", &self.default_value)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("display_order", &self.display_order)?;
        out.put("entity_type", &self.entity_type)?;
        out.put("id", &self.id)?;
        out.put("key", &self.key)?;
        out.put("name", &self.name)?;
        out.put("required", &self.required)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "updated_at", &self.updated_at)?;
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
