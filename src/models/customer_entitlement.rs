// this file is @generated
use super::{
    entitlement_level::EntitlementLevel, entitlement_value::EntitlementValue,
    feature_kind::FeatureKind, feature_ref::FeatureRef, included_by::IncludedBy,
    product_ref::ProductRef, resource_type_ref::ResourceTypeRef,
};

/// A feature as the customer may use it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerEntitlement {
    /// The resource type the feature applies per; none: the customer.
    pub applies_per: Option<ResourceTypeRef>,

    /// The feature's values of the tenant's feature properties, by key.
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,

    pub feature: FeatureRef,

    pub included_by: IncludedBy,

    /// The primary level first.
    pub levels: Vec<EntitlementLevel>,

    /// The feature's name.
    pub name: String,

    /// The product the feature belongs to; none for a feature of the whole catalog.
    pub product: Option<ProductRef>,

    pub r#type: FeatureKind,

    /// What a number or a limit counts.
    pub unit: Option<String>,

    /// The primary level's value, capped by the other levels; absent: not entitled.
    pub value: Option<EntitlementValue>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerEntitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        custom_properties: std::collections::HashMap<String, serde_json::Value>,
        feature: FeatureRef,
        included_by: impl Into<IncludedBy>,
        levels: Vec<EntitlementLevel>,
        name: impl Into<String>,
        r#type: impl Into<FeatureKind>,
    ) -> Self {
        Self {
            applies_per: None,
            custom_properties,
            feature,
            included_by: included_by.into(),
            levels,
            name: name.into(),
            product: None,
            r#type: r#type.into(),
            unit: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerEntitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("applies_per")?;
        let field_1 = fields.required("custom_properties")?;
        let field_2 = fields.required("feature")?;
        let field_3 = fields.required("included_by")?;
        let field_4 = fields.required("levels")?;
        let field_5 = fields.required("name")?;
        let field_6 = fields.optional("product")?;
        let field_7 = fields.required("type")?;
        let field_8 = fields.optional("unit")?;
        let field_9 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            applies_per: field_0,
            custom_properties: field_1,
            feature: field_2,
            included_by: field_3,
            levels: field_4,
            name: field_5,
            product: field_6,
            r#type: field_7,
            unit: field_8,
            value: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerEntitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applies_per", &self.applies_per)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("feature", &self.feature)?;
        out.put("included_by", &self.included_by)?;
        out.put("levels", &self.levels)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerEntitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerEntitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
