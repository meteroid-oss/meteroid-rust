// this file is @generated
use super::{
    entitlement_effect::EntitlementEffect, entitlement_value::EntitlementValue, policy::Policy,
};

/// A merge patch of an override: a field left out is unchanged, `null` clears it (except
/// `value` and `effect`, which cannot be cleared). The feature, the level and the resource are
/// fixed: revoke the row and create another to change them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateEntitlementOverride {
    pub condition: Option<Option<std::collections::HashMap<String, Vec<String>>>>,

    pub effect: Option<Option<EntitlementEffect>>,

    pub policy: Option<Option<Policy>>,

    pub reason: Option<Option<String>>,

    pub valid_from: Option<Option<chrono::DateTime<chrono::Utc>>>,

    pub valid_until: Option<Option<chrono::DateTime<chrono::Utc>>>,

    pub value: Option<Option<EntitlementValue>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateEntitlementOverride {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            condition: None,
            effect: None,
            policy: None,
            reason: None,
            valid_from: None,
            valid_until: None,
            value: None,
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

    /// Sets `value`.
    #[must_use]
    pub fn value(mut self, value: impl Into<EntitlementValue>) -> Self {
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

impl crate::models::codec::Decode for UpdateEntitlementOverride {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("condition")?;
        let field_1 = fields.nullable("effect")?;
        let field_2 = fields.nullable("policy")?;
        let field_3 = fields.nullable("reason")?;
        let field_4 = fields.nullable("valid_from")?;
        let field_5 = fields.nullable("valid_until")?;
        let field_6 = fields.nullable("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            effect: field_1,
            policy: field_2,
            reason: field_3,
            valid_from: field_4,
            valid_until: field_5,
            value: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateEntitlementOverride {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        crate::models::codec::put_some(out, "effect", &self.effect)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::put_some(out, "valid_until", &self.valid_until)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateEntitlementOverride {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateEntitlementOverride {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
