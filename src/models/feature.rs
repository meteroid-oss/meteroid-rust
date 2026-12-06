// this file is @generated
use super::{
    entitlement::Entitlement, feature_id::FeatureId, feature_status::FeatureStatus,
    feature_type::FeatureType, product_ref::ProductRef, resource_type_ref::ResourceTypeRef,
};

/// What a customer may use: on or off, a value or a limit, checked by its `code` and granted by
/// its default rows and those of plans, add-ons, subscriptions and customers.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Feature {
    /// The resource type it applies per (each site has its own value); none: the customer as a
    /// whole. A customer is entitled only where a row gives a value at this level.
    pub applies_per: Option<ResourceTypeRef>,

    /// `status` is `archived`, as every archivable resource says it.
    pub archived: bool,

    /// What an application checks; unique among live features, immutable.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    /// Values of the tenant's feature properties, by key.
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,

    /// The feature's default rows, before any plan applies: each reaches the customers holding
    /// its product (`reach: held`) or every customer (`reach: everyone`).
    pub defaults: Vec<Entitlement>,

    pub description: Option<String>,

    /// Features of one product sharing a group are listed together, as one row.
    pub group: Option<String>,

    pub id: FeatureId,

    pub name: String,

    /// The product it belongs to; none: every product's.
    pub product: Option<ProductRef>,

    pub status: FeatureStatus,

    pub r#type: FeatureType,

    /// What a number or a limit counts (`projects`, `requests per minute`).
    pub unit: Option<String>,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Feature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        custom_properties: std::collections::HashMap<String, serde_json::Value>,
        defaults: Vec<Entitlement>,
        id: impl Into<FeatureId>,
        name: impl Into<String>,
        status: impl Into<FeatureStatus>,
        r#type: impl Into<FeatureType>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            applies_per: None,
            archived,
            code: code.into(),
            created_at,
            custom_properties,
            defaults,
            description: None,
            group: None,
            id: id.into(),
            name: name.into(),
            product: None,
            status: status.into(),
            r#type: r#type.into(),
            unit: None,
            updated_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Feature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("applies_per")?;
        let field_1 = fields.required("archived")?;
        let field_2 = fields.required("code")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.required("custom_properties")?;
        let field_5 = fields.required("defaults")?;
        let field_6 = fields.optional("description")?;
        let field_7 = fields.optional("group")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("name")?;
        let field_10 = fields.optional("product")?;
        let field_11 = fields.required("status")?;
        let field_12 = fields.required("type")?;
        let field_13 = fields.optional("unit")?;
        let field_14 = fields.required("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            applies_per: field_0,
            archived: field_1,
            code: field_2,
            created_at: field_3,
            custom_properties: field_4,
            defaults: field_5,
            description: field_6,
            group: field_7,
            id: field_8,
            name: field_9,
            product: field_10,
            status: field_11,
            r#type: field_12,
            unit: field_13,
            updated_at: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Feature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applies_per", &self.applies_per)?;
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("defaults", &self.defaults)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "group", &self.group)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        out.put("status", &self.status)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Feature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Feature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
