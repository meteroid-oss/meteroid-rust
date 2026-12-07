// this file is @generated
use super::{
    entitlement_effect::EntitlementEffect, entitlement_value::EntitlementValue,
    level_kind::LevelKind, policy::Policy, resource_name::ResourceName,
};

/// A customer's override: a row on the customer, or with `resource` for one of its stored
/// resources only. `effect` is `raise_to` by default, so a plan granting more still wins.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateEntitlementOverride {
    pub condition: Option<Option<std::collections::HashMap<String, Vec<String>>>>,

    /// `raise_to` (the default), `set` or `cap_at`. A text, json or unordered select value
    /// takes `set` only.
    pub effect: Option<Option<EntitlementEffect>>,

    /// The feature, by code or id.
    pub feature: String,

    /// Left out, the feature's level: per resource of its `applies_per`, else the customer. An
    /// on/off feature takes none: the override applies to each resource.
    pub level: Option<Option<LevelKind>>,

    /// A limit's `set` override only: its own policy, in place of the feature's.
    pub policy: Option<Option<Policy>>,

    pub reason: Option<Option<String>>,

    /// A stored resource of the customer, `{"id": …}` or `{"type": …, "key": …}`: the override
    /// applies to it alone.
    pub resource: Option<Option<ResourceName>>,

    /// With `level: resource_type`: the type, by code or id.
    pub resource_type: Option<Option<String>>,

    pub valid_from: Option<Option<chrono::DateTime<chrono::Utc>>>,

    pub valid_until: Option<Option<chrono::DateTime<chrono::Utc>>>,

    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateEntitlementOverride {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: impl Into<String>, value: impl Into<EntitlementValue>) -> Self {
        Self {
            condition: None,
            effect: None,
            feature: feature.into(),
            level: None,
            policy: None,
            reason: None,
            resource: None,
            resource_type: None,
            valid_from: None,
            valid_until: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `condition`.
    #[must_use]
    pub fn condition(
        mut self,
        condition: impl Into<std::collections::HashMap<String, Vec<String>>>,
    ) -> Self {
        self.condition = Some(Some(condition.into()));
        self
    }

    /// Sends `condition` as `null`, clearing it.
    #[must_use]
    pub fn clear_condition(mut self) -> Self {
        self.condition = Some(None);
        self
    }

    /// Sets `effect`.
    #[must_use]
    pub fn effect(mut self, effect: impl Into<EntitlementEffect>) -> Self {
        self.effect = Some(Some(effect.into()));
        self
    }

    /// Sends `effect` as `null`, clearing it.
    #[must_use]
    pub fn clear_effect(mut self) -> Self {
        self.effect = Some(None);
        self
    }

    /// Sets `level`.
    #[must_use]
    pub fn level(mut self, level: impl Into<LevelKind>) -> Self {
        self.level = Some(Some(level.into()));
        self
    }

    /// Sends `level` as `null`, clearing it.
    #[must_use]
    pub fn clear_level(mut self) -> Self {
        self.level = Some(None);
        self
    }

    /// Sets `policy`.
    #[must_use]
    pub fn policy(mut self, policy: impl Into<Policy>) -> Self {
        self.policy = Some(Some(policy.into()));
        self
    }

    /// Sends `policy` as `null`, clearing it.
    #[must_use]
    pub fn clear_policy(mut self) -> Self {
        self.policy = Some(None);
        self
    }

    /// Sets `reason`.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(Some(reason.into()));
        self
    }

    /// Sends `reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_reason(mut self) -> Self {
        self.reason = Some(None);
        self
    }

    /// Sets `resource`.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<ResourceName>) -> Self {
        self.resource = Some(Some(resource.into()));
        self
    }

    /// Sends `resource` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource(mut self) -> Self {
        self.resource = Some(None);
        self
    }

    /// Sets `resource_type`.
    #[must_use]
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = Some(Some(resource_type.into()));
        self
    }

    /// Sends `resource_type` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource_type(mut self) -> Self {
        self.resource_type = Some(None);
        self
    }

    /// Sets `valid_from`.
    #[must_use]
    pub fn valid_from(mut self, valid_from: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.valid_from = Some(Some(valid_from.into()));
        self
    }

    /// Sends `valid_from` as `null`, clearing it.
    #[must_use]
    pub fn clear_valid_from(mut self) -> Self {
        self.valid_from = Some(None);
        self
    }

    /// Sets `valid_until`.
    #[must_use]
    pub fn valid_until(mut self, valid_until: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.valid_until = Some(Some(valid_until.into()));
        self
    }

    /// Sends `valid_until` as `null`, clearing it.
    #[must_use]
    pub fn clear_valid_until(mut self) -> Self {
        self.valid_until = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateEntitlementOverride {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("condition")?;
        let field_1 = fields.nullable("effect")?;
        let field_2 = fields.required("feature")?;
        let field_3 = fields.nullable("level")?;
        let field_4 = fields.nullable("policy")?;
        let field_5 = fields.nullable("reason")?;
        let field_6 = fields.nullable("resource")?;
        let field_7 = fields.nullable("resource_type")?;
        let field_8 = fields.nullable("valid_from")?;
        let field_9 = fields.nullable("valid_until")?;
        let field_10 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            effect: field_1,
            feature: field_2,
            level: field_3,
            policy: field_4,
            reason: field_5,
            resource: field_6,
            resource_type: field_7,
            valid_from: field_8,
            valid_until: field_9,
            value: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateEntitlementOverride {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        crate::models::codec::put_some(out, "effect", &self.effect)?;
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "resource_type", &self.resource_type)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::put_some(out, "valid_until", &self.valid_until)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateEntitlementOverride {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateEntitlementOverride {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
