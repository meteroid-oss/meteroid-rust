// this file is @generated
use super::{
    entitlement_condition::EntitlementCondition, entitlement_effect::EntitlementEffect,
    entitlement_level::EntitlementLevel, entitlement_value::EntitlementValue,
    feature_id::FeatureId, feature_policy::FeaturePolicy,
};

/// One row to create. `effect` defaults to the source's: Set to for defaults, plans,
/// subscriptions and customer overrides, Add (several instances) or Raise to for add-ons.
#[derive(Clone, Debug, PartialEq)]
pub struct EntitlementSpecRequest {
    pub condition: Option<Option<EntitlementCondition>>,

    pub effect: Option<Option<EntitlementEffect>>,

    pub feature_id: FeatureId,

    pub level: Option<EntitlementLevel>,

    pub level_type_id: Option<Option<String>>,

    /// Set to rows only.
    pub policy_override: Option<Option<FeaturePolicy>>,

    pub reason: Option<Option<String>>,

    pub valid_from: Option<Option<chrono::DateTime<chrono::Utc>>>,

    pub valid_until: Option<Option<chrono::DateTime<chrono::Utc>>>,

    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementSpecRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature_id: impl Into<FeatureId>, value: impl Into<EntitlementValue>) -> Self {
        Self {
            condition: None,
            effect: None,
            feature_id: feature_id.into(),
            level: None,
            level_type_id: None,
            policy_override: None,
            reason: None,
            valid_from: None,
            valid_until: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `condition`.
    #[must_use]
    pub fn condition(mut self, condition: impl Into<EntitlementCondition>) -> Self {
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
    pub fn level(mut self, level: impl Into<EntitlementLevel>) -> Self {
        self.level = Some(level.into());
        self
    }

    /// Sets `level_type_id`.
    #[must_use]
    pub fn level_type_id(mut self, level_type_id: impl Into<String>) -> Self {
        self.level_type_id = Some(Some(level_type_id.into()));
        self
    }

    /// Sends `level_type_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_level_type_id(mut self) -> Self {
        self.level_type_id = Some(None);
        self
    }

    /// Sets `policy_override`.
    #[must_use]
    pub fn policy_override(mut self, policy_override: impl Into<FeaturePolicy>) -> Self {
        self.policy_override = Some(Some(policy_override.into()));
        self
    }

    /// Sends `policy_override` as `null`, clearing it.
    #[must_use]
    pub fn clear_policy_override(mut self) -> Self {
        self.policy_override = Some(None);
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

impl crate::models::codec::Decode for EntitlementSpecRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("condition")?;
        let field_1 = fields.nullable("effect")?;
        let field_2 = fields.required("feature_id")?;
        let field_3 = fields.optional("level")?;
        let field_4 = fields.nullable("level_type_id")?;
        let field_5 = fields.nullable("policy_override")?;
        let field_6 = fields.nullable("reason")?;
        let field_7 = fields.nullable("valid_from")?;
        let field_8 = fields.nullable("valid_until")?;
        let field_9 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            effect: field_1,
            feature_id: field_2,
            level: field_3,
            level_type_id: field_4,
            policy_override: field_5,
            reason: field_6,
            valid_from: field_7,
            valid_until: field_8,
            value: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementSpecRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        crate::models::codec::put_some(out, "effect", &self.effect)?;
        out.put("feature_id", &self.feature_id)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "level_type_id", &self.level_type_id)?;
        crate::models::codec::put_some(out, "policy_override", &self.policy_override)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::put_some(out, "valid_until", &self.valid_until)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementSpecRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementSpecRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
