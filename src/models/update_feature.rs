// this file is @generated
use super::{entitlement_input::EntitlementInput, update_feature_type::UpdateFeatureType};

/// A merge patch of the feature as written. The code never changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateFeature {
    /// `null`: the customer. Refused while the feature has rows, or counts reported by your app.
    pub applies_per: Option<Option<String>>,

    /// Merged by key: `null` removes a property.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// Replaces the default rows; `[]` removes them.
    pub defaults: Option<Option<Vec<EntitlementInput>>>,

    pub description: Option<Option<String>>,

    /// `null` removes it.
    pub group: Option<Option<String>>,

    pub name: Option<Option<String>>,

    /// `null`: every product's.
    pub product: Option<Option<String>>,

    pub r#type: Option<Option<UpdateFeatureType>>,

    pub unit: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateFeature {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            applies_per: None,
            custom_properties: None,
            defaults: None,
            description: None,
            group: None,
            name: None,
            product: None,
            r#type: None,
            unit: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `applies_per`.
    #[must_use]
    pub fn applies_per(mut self, applies_per: impl Into<String>) -> Self {
        self.applies_per = Some(Some(applies_per.into()));
        self
    }

    /// Sends `applies_per` as `null`, clearing it.
    #[must_use]
    pub fn clear_applies_per(mut self) -> Self {
        self.applies_per = Some(None);
        self
    }

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(
        mut self,
        custom_properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.custom_properties = Some(Some(custom_properties.into()));
        self
    }

    /// Sends `custom_properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_custom_properties(mut self) -> Self {
        self.custom_properties = Some(None);
        self
    }

    /// Sets `defaults`.
    #[must_use]
    pub fn defaults(mut self, defaults: impl Into<Vec<EntitlementInput>>) -> Self {
        self.defaults = Some(Some(defaults.into()));
        self
    }

    /// Sends `defaults` as `null`, clearing it.
    #[must_use]
    pub fn clear_defaults(mut self) -> Self {
        self.defaults = Some(None);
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

    /// Sets `group`.
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(Some(group.into()));
        self
    }

    /// Sends `group` as `null`, clearing it.
    #[must_use]
    pub fn clear_group(mut self) -> Self {
        self.group = Some(None);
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

    /// Sets `product`.
    #[must_use]
    pub fn product(mut self, product: impl Into<String>) -> Self {
        self.product = Some(Some(product.into()));
        self
    }

    /// Sends `product` as `null`, clearing it.
    #[must_use]
    pub fn clear_product(mut self) -> Self {
        self.product = Some(None);
        self
    }

    /// Sets `type`.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<UpdateFeatureType>) -> Self {
        self.r#type = Some(Some(r#type.into()));
        self
    }

    /// Sends `type` as `null`, clearing it.
    #[must_use]
    pub fn clear_type(mut self) -> Self {
        self.r#type = Some(None);
        self
    }

    /// Sets `unit`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(Some(unit.into()));
        self
    }

    /// Sends `unit` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit(mut self) -> Self {
        self.unit = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateFeature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("applies_per")?;
        let field_1 = fields.nullable("custom_properties")?;
        let field_2 = fields.nullable("defaults")?;
        let field_3 = fields.nullable("description")?;
        let field_4 = fields.nullable("group")?;
        let field_5 = fields.nullable("name")?;
        let field_6 = fields.nullable("product")?;
        let field_7 = fields.nullable("type")?;
        let field_8 = fields.nullable("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            applies_per: field_0,
            custom_properties: field_1,
            defaults: field_2,
            description: field_3,
            group: field_4,
            name: field_5,
            product: field_6,
            r#type: field_7,
            unit: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateFeature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applies_per", &self.applies_per)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "defaults", &self.defaults)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "group", &self.group)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::put_some(out, "type", &self.r#type)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateFeature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateFeature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
