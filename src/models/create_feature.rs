// this file is @generated
use super::{entitlement_input::EntitlementInput, feature_type::FeatureType};

/// A feature to create, with its default rows.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateFeature {
    /// A resource type, by code or id, for a value per resource (per site); none: the customer
    /// as a whole.
    pub applies_per: Option<Option<String>>,

    /// Lowercase letters, digits, `-` and `_`, starting with a letter or a digit; at most 128.
    pub code: String,

    /// Values of the tenant's feature properties, by key, checked against their definitions
    /// (`GET /custom-property-definitions`).
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// The default rows, each naming this feature (its code), before any plan applies: where
    /// its product is held, or for every customer with `reach: everyone`.
    pub defaults: Option<Vec<EntitlementInput>>,

    pub description: Option<Option<String>>,

    /// Features of one product sharing a group are listed together, as one row; at most 64
    /// characters.
    pub group: Option<Option<String>>,

    pub name: String,

    /// The product it belongs to, by code or id; none: every product's.
    pub product: Option<Option<String>>,

    pub r#type: FeatureType,

    /// A number's or a limit's.
    pub unit: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateFeature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        r#type: impl Into<FeatureType>,
    ) -> Self {
        Self {
            applies_per: None,
            code: code.into(),
            custom_properties: None,
            defaults: None,
            description: None,
            group: None,
            name: name.into(),
            product: None,
            r#type: r#type.into(),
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
        self.defaults = Some(defaults.into());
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

impl crate::models::codec::Decode for CreateFeature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("applies_per")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.nullable("custom_properties")?;
        let field_3 = fields.optional("defaults")?;
        let field_4 = fields.nullable("description")?;
        let field_5 = fields.nullable("group")?;
        let field_6 = fields.required("name")?;
        let field_7 = fields.nullable("product")?;
        let field_8 = fields.required("type")?;
        let field_9 = fields.nullable("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            applies_per: field_0,
            code: field_1,
            custom_properties: field_2,
            defaults: field_3,
            description: field_4,
            group: field_5,
            name: field_6,
            product: field_7,
            r#type: field_8,
            unit: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateFeature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applies_per", &self.applies_per)?;
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "defaults", &self.defaults)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "group", &self.group)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateFeature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateFeature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
