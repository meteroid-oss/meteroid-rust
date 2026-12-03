// this file is @generated
use super::{
    entitlement_value::EntitlementValue, feature_kind::FeatureKind,
    feature_limit_spec::FeatureLimitSpec, feature_policy::FeaturePolicy, feature_type::FeatureType,
    feature_value_spec::FeatureValueSpec, product_id::ProductId,
};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateFeatureRequest {
    /// Unique key used to reference this feature in your code. Cannot be changed after creation.
    pub code: String,

    pub description: Option<Option<String>>,

    /// Feature-level (default) entitlement, applied to all subscriptions as the lowest-priority.
    pub entitlement: Option<Option<EntitlementValue>>,

    /// Deprecated: send `kind`. `METERED` is a `LIMIT` counted from events, a `CONFIG` boolean is
    /// `BOOLEAN`, any other `CONFIG` a `VALUE` (`MAP` is `JSON`). With `kind`, both must agree.
    pub feature_type: Option<Option<FeatureType>>,

    /// Fixed at creation. Required, unless the deprecated `feature_type` is sent.
    pub kind: Option<Option<FeatureKind>>,

    /// The resource type the feature applies per (`rty_…`). Omit for the customer.
    pub level: Option<Option<String>>,

    /// `LIMIT` only.
    pub limit: Option<Option<FeatureLimitSpec>>,

    pub name: String,

    /// Limits only.
    pub policy: Option<Option<FeaturePolicy>>,

    /// Product this feature belongs to. Omit for a tenant-global feature.
    pub product_id: Option<Option<ProductId>>,

    pub unit: Option<Option<String>>,

    /// `VALUE` only.
    pub value: Option<Option<FeatureValueSpec>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateFeatureRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            description: None,
            entitlement: None,
            feature_type: None,
            kind: None,
            level: None,
            limit: None,
            name: name.into(),
            policy: None,
            product_id: None,
            unit: None,
            value: None,
            extra: serde_json::Map::new(),
        }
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

    /// Sets `entitlement`.
    #[must_use]
    pub fn entitlement(mut self, entitlement: impl Into<EntitlementValue>) -> Self {
        self.entitlement = Some(Some(entitlement.into()));
        self
    }

    /// Sends `entitlement` as `null`, clearing it.
    #[must_use]
    pub fn clear_entitlement(mut self) -> Self {
        self.entitlement = Some(None);
        self
    }

    /// Sets `feature_type`.
    #[must_use]
    pub fn feature_type(mut self, feature_type: impl Into<FeatureType>) -> Self {
        self.feature_type = Some(Some(feature_type.into()));
        self
    }

    /// Sends `feature_type` as `null`, clearing it.
    #[must_use]
    pub fn clear_feature_type(mut self) -> Self {
        self.feature_type = Some(None);
        self
    }

    /// Sets `kind`.
    #[must_use]
    pub fn kind(mut self, kind: impl Into<FeatureKind>) -> Self {
        self.kind = Some(Some(kind.into()));
        self
    }

    /// Sends `kind` as `null`, clearing it.
    #[must_use]
    pub fn clear_kind(mut self) -> Self {
        self.kind = Some(None);
        self
    }

    /// Sets `level`.
    #[must_use]
    pub fn level(mut self, level: impl Into<String>) -> Self {
        self.level = Some(Some(level.into()));
        self
    }

    /// Sends `level` as `null`, clearing it.
    #[must_use]
    pub fn clear_level(mut self) -> Self {
        self.level = Some(None);
        self
    }

    /// Sets `limit`.
    #[must_use]
    pub fn limit(mut self, limit: impl Into<FeatureLimitSpec>) -> Self {
        self.limit = Some(Some(limit.into()));
        self
    }

    /// Sends `limit` as `null`, clearing it.
    #[must_use]
    pub fn clear_limit(mut self) -> Self {
        self.limit = Some(None);
        self
    }

    /// Sets `policy`.
    #[must_use]
    pub fn policy(mut self, policy: impl Into<FeaturePolicy>) -> Self {
        self.policy = Some(Some(policy.into()));
        self
    }

    /// Sends `policy` as `null`, clearing it.
    #[must_use]
    pub fn clear_policy(mut self) -> Self {
        self.policy = Some(None);
        self
    }

    /// Sets `product_id`.
    #[must_use]
    pub fn product_id(mut self, product_id: impl Into<ProductId>) -> Self {
        self.product_id = Some(Some(product_id.into()));
        self
    }

    /// Sends `product_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_product_id(mut self) -> Self {
        self.product_id = Some(None);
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

    /// Sets `value`.
    #[must_use]
    pub fn value(mut self, value: impl Into<FeatureValueSpec>) -> Self {
        self.value = Some(Some(value.into()));
        self
    }

    /// Sends `value` as `null`, clearing it.
    #[must_use]
    pub fn clear_value(mut self) -> Self {
        self.value = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateFeatureRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.nullable("entitlement")?;
        let field_3 = fields.nullable("feature_type")?;
        let field_4 = fields.nullable("kind")?;
        let field_5 = fields.nullable("level")?;
        let field_6 = fields.nullable("limit")?;
        let field_7 = fields.required("name")?;
        let field_8 = fields.nullable("policy")?;
        let field_9 = fields.nullable("product_id")?;
        let field_10 = fields.nullable("unit")?;
        let field_11 = fields.nullable("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            description: field_1,
            entitlement: field_2,
            feature_type: field_3,
            kind: field_4,
            level: field_5,
            limit: field_6,
            name: field_7,
            policy: field_8,
            product_id: field_9,
            unit: field_10,
            value: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateFeatureRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlement", &self.entitlement)?;
        crate::models::codec::put_some(out, "feature_type", &self.feature_type)?;
        crate::models::codec::put_some(out, "kind", &self.kind)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "product_id", &self.product_id)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateFeatureRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateFeatureRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
