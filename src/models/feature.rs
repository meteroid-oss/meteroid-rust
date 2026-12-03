// this file is @generated
use super::{
    entitlement::Entitlement, entitlement_product_ref::EntitlementProductRef,
    feature_id::FeatureId, feature_kind::FeatureKind, feature_limit_spec::FeatureLimitSpec,
    feature_policy::FeaturePolicy, feature_status::FeatureStatus, feature_type::FeatureType,
    feature_value_spec::FeatureValueSpec,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Feature {
    /// Unique key used to reference this feature in your code. Cannot be changed after creation.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The feature's default rows, the lowest tier.
    pub defaults: Vec<Entitlement>,

    pub description: Option<String>,

    /// Deprecated: the first of `defaults`.
    pub entitlement: Option<Entitlement>,

    /// Deprecated: read `kind`; absent for a limit counted by your app or from a credit balance.
    /// Removed once every client reads `kind`.
    pub feature_type: Option<FeatureType>,

    pub id: FeatureId,

    pub kind: FeatureKind,

    /// The resource type the feature applies per; absent: the customer.
    pub level: Option<String>,

    pub limit: Option<FeatureLimitSpec>,

    pub name: String,

    pub policy: Option<FeaturePolicy>,

    /// Product this feature belongs to.
    pub product: Option<EntitlementProductRef>,

    pub status: FeatureStatus,

    pub unit: Option<String>,

    pub value: Option<FeatureValueSpec>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Feature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        defaults: Vec<Entitlement>,
        id: impl Into<FeatureId>,
        kind: impl Into<FeatureKind>,
        name: impl Into<String>,
        status: impl Into<FeatureStatus>,
    ) -> Self {
        Self {
            code: code.into(),
            created_at,
            defaults,
            description: None,
            entitlement: None,
            feature_type: None,
            id: id.into(),
            kind: kind.into(),
            level: None,
            limit: None,
            name: name.into(),
            policy: None,
            product: None,
            status: status.into(),
            unit: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Feature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("defaults")?;
        let field_3 = fields.optional("description")?;
        let field_4 = fields.optional("entitlement")?;
        let field_5 = fields.optional("feature_type")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("kind")?;
        let field_8 = fields.optional("level")?;
        let field_9 = fields.optional("limit")?;
        let field_10 = fields.required("name")?;
        let field_11 = fields.optional("policy")?;
        let field_12 = fields.optional("product")?;
        let field_13 = fields.required("status")?;
        let field_14 = fields.optional("unit")?;
        let field_15 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            created_at: field_1,
            defaults: field_2,
            description: field_3,
            entitlement: field_4,
            feature_type: field_5,
            id: field_6,
            kind: field_7,
            level: field_8,
            limit: field_9,
            name: field_10,
            policy: field_11,
            product: field_12,
            status: field_13,
            unit: field_14,
            value: field_15,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Feature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        out.put("defaults", &self.defaults)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlement", &self.entitlement)?;
        crate::models::codec::put_some(out, "feature_type", &self.feature_type)?;
        out.put("id", &self.id)?;
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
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
