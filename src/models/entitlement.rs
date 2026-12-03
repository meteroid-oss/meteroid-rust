// this file is @generated
use super::{
    actor::Actor, entitlement_condition::EntitlementCondition,
    entitlement_effect::EntitlementEffect, entitlement_id::EntitlementId,
    entitlement_level::EntitlementLevel, entitlement_value::EntitlementValue,
    feature_id::FeatureId, feature_policy::FeaturePolicy,
};

/// One row. `id` is its lineage: an edit revokes the row and writes a successor under the same id.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Entitlement {
    pub condition: Option<EntitlementCondition>,

    /// When the lineage was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub created_by: Option<Actor>,

    pub effect: EntitlementEffect,

    pub feature_id: FeatureId,

    pub id: EntitlementId,

    pub level: EntitlementLevel,

    pub level_type_id: Option<String>,

    pub policy_override: Option<FeaturePolicy>,

    pub reason: Option<String>,

    /// A customer override on one stored resource.
    pub resource_id: Option<String>,

    /// History rows: when an edit replaced the row, or it was deleted.
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,

    pub revoked_by: Option<String>,

    /// When this row was written.
    pub updated_at: chrono::DateTime<chrono::Utc>,

    pub valid_from: Option<chrono::DateTime<chrono::Utc>>,

    pub valid_until: Option<chrono::DateTime<chrono::Utc>>,

    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Entitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        effect: impl Into<EntitlementEffect>,
        feature_id: impl Into<FeatureId>,
        id: impl Into<EntitlementId>,
        level: impl Into<EntitlementLevel>,
        updated_at: chrono::DateTime<chrono::Utc>,
        value: impl Into<EntitlementValue>,
    ) -> Self {
        Self {
            condition: None,
            created_at,
            created_by: None,
            effect: effect.into(),
            feature_id: feature_id.into(),
            id: id.into(),
            level: level.into(),
            level_type_id: None,
            policy_override: None,
            reason: None,
            resource_id: None,
            revoked_at: None,
            revoked_by: None,
            updated_at,
            valid_from: None,
            valid_until: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Entitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("condition")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.optional("created_by")?;
        let field_3 = fields.required("effect")?;
        let field_4 = fields.required("feature_id")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.required("level")?;
        let field_7 = fields.optional("level_type_id")?;
        let field_8 = fields.optional("policy_override")?;
        let field_9 = fields.optional("reason")?;
        let field_10 = fields.optional("resource_id")?;
        let field_11 = fields.optional("revoked_at")?;
        let field_12 = fields.optional("revoked_by")?;
        let field_13 = fields.required("updated_at")?;
        let field_14 = fields.optional("valid_from")?;
        let field_15 = fields.optional("valid_until")?;
        let field_16 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            created_at: field_1,
            created_by: field_2,
            effect: field_3,
            feature_id: field_4,
            id: field_5,
            level: field_6,
            level_type_id: field_7,
            policy_override: field_8,
            reason: field_9,
            resource_id: field_10,
            revoked_at: field_11,
            revoked_by: field_12,
            updated_at: field_13,
            valid_from: field_14,
            valid_until: field_15,
            value: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Entitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "created_by", &self.created_by)?;
        out.put("effect", &self.effect)?;
        out.put("feature_id", &self.feature_id)?;
        out.put("id", &self.id)?;
        out.put("level", &self.level)?;
        crate::models::codec::put_some(out, "level_type_id", &self.level_type_id)?;
        crate::models::codec::put_some(out, "policy_override", &self.policy_override)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        crate::models::codec::put_some(out, "revoked_at", &self.revoked_at)?;
        crate::models::codec::put_some(out, "revoked_by", &self.revoked_by)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::put_some(out, "valid_until", &self.valid_until)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Entitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Entitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
