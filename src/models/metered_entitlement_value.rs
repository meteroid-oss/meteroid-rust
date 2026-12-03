// this file is @generated
use super::{entitlement_overage_behavior::EntitlementOverageBehavior, reset_period::ResetPeriod};

/// A limit: no `limit` is unlimited, `enabled: false` is off. Resets, behavior at the limit and
/// thresholds are the feature's `policy` or a Set to row's `policy_override`. The deprecated terms
/// are read on writes: a Set to row takes them as its override, others refuse them unless equal.
#[derive(Clone, Debug, PartialEq)]
pub struct MeteredEntitlementValue {
    pub enabled: Option<bool>,

    /// Deprecated: the policy's `grace_pct`.
    #[deprecated]
    pub grace_pct: Option<i32>,

    /// Deprecated: no longer supported, a limit applies per resource instead (`level`). Only
    /// `null` is accepted.
    #[deprecated]
    pub group_by: Option<String>,

    pub limit: Option<rust_decimal::Decimal>,

    /// Deprecated: the policy's `at_limit` (`ALLOW` is `ALLOW_AND_BILL`, `BLOCK` is `DENY`).
    pub overage_behavior: Option<EntitlementOverageBehavior>,

    /// Deprecated: the policy's `resets` and `period`. Write-only, like the terms below: one
    /// omitted keeps the policy in effect; `null` sets the others to their default.
    pub reset_period: Option<ResetPeriod>,

    /// Deprecated: the policy's `thresholds`.
    #[deprecated]
    pub thresholds: Option<Vec<i32>>,

    pub r#type: String,

    /// Deprecated: a single threshold, read only when `thresholds` is omitted or empty.
    #[deprecated]
    pub warning_threshold_pct: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeteredEntitlementValue {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        #[allow(deprecated)]
        Self {
            enabled: None,
            grace_pct: None,
            group_by: None,
            limit: None,
            overage_behavior: None,
            reset_period: None,
            thresholds: None,
            r#type: "METERED".into(),
            warning_threshold_pct: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `enabled`.
    #[must_use]
    pub fn enabled(mut self, enabled: impl Into<bool>) -> Self {
        self.enabled = Some(enabled.into());
        self
    }

    /// Sets `grace_pct`.
    #[must_use]
    #[deprecated]
    #[allow(deprecated)]
    pub fn grace_pct(mut self, grace_pct: impl Into<i32>) -> Self {
        self.grace_pct = Some(grace_pct.into());
        self
    }

    /// Sets `group_by`.
    #[must_use]
    #[deprecated]
    #[allow(deprecated)]
    pub fn group_by(mut self, group_by: impl Into<String>) -> Self {
        self.group_by = Some(group_by.into());
        self
    }

    /// Sets `limit`.
    #[must_use]
    pub fn limit(mut self, limit: impl Into<rust_decimal::Decimal>) -> Self {
        self.limit = Some(limit.into());
        self
    }

    /// Sets `overage_behavior`.
    #[must_use]
    pub fn overage_behavior(
        mut self,
        overage_behavior: impl Into<EntitlementOverageBehavior>,
    ) -> Self {
        self.overage_behavior = Some(overage_behavior.into());
        self
    }

    /// Sets `reset_period`.
    #[must_use]
    pub fn reset_period(mut self, reset_period: impl Into<ResetPeriod>) -> Self {
        self.reset_period = Some(reset_period.into());
        self
    }

    /// Sets `thresholds`.
    #[must_use]
    #[deprecated]
    #[allow(deprecated)]
    pub fn thresholds(mut self, thresholds: impl Into<Vec<i32>>) -> Self {
        self.thresholds = Some(thresholds.into());
        self
    }

    /// Sets `warning_threshold_pct`.
    #[must_use]
    #[deprecated]
    #[allow(deprecated)]
    pub fn warning_threshold_pct(mut self, warning_threshold_pct: impl Into<i32>) -> Self {
        self.warning_threshold_pct = Some(warning_threshold_pct.into());
        self
    }
}

#[allow(deprecated)]
impl crate::models::codec::Decode for MeteredEntitlementValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("enabled")?;
        let field_1 = fields.optional("grace_pct")?;
        let field_2 = fields.optional("group_by")?;
        let field_3 = fields.optional("limit")?;
        let field_4 = fields.optional("overage_behavior")?;
        let field_5 = fields.optional("reset_period")?;
        let field_6 = fields.optional("thresholds")?;
        let field_7 = fields.required("type")?;
        let field_8 = fields.optional("warning_threshold_pct")?;
        let rest = fields.rest()?;
        Ok(Self {
            enabled: field_0,
            grace_pct: field_1,
            group_by: field_2,
            limit: field_3,
            overage_behavior: field_4,
            reset_period: field_5,
            thresholds: field_6,
            r#type: field_7,
            warning_threshold_pct: field_8,
            extra: rest,
        })
    }
}

#[allow(deprecated)]
impl crate::models::codec::Encode for MeteredEntitlementValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "enabled", &self.enabled)?;
        crate::models::codec::put_some(out, "grace_pct", &self.grace_pct)?;
        crate::models::codec::put_some(out, "group_by", &self.group_by)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        crate::models::codec::put_some(out, "overage_behavior", &self.overage_behavior)?;
        crate::models::codec::put_some(out, "reset_period", &self.reset_period)?;
        crate::models::codec::put_some(out, "thresholds", &self.thresholds)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "warning_threshold_pct", &self.warning_threshold_pct)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeteredEntitlementValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeteredEntitlementValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `METERED`.
impl Default for MeteredEntitlementValue {
    fn default() -> Self {
        #[allow(deprecated)]
        Self {
            enabled: Default::default(),
            grace_pct: Default::default(),
            group_by: Default::default(),
            limit: Default::default(),
            overage_behavior: Default::default(),
            reset_period: Default::default(),
            thresholds: Default::default(),
            r#type: "METERED".into(),
            warning_threshold_pct: Default::default(),
            extra: serde_json::Map::new(),
        }
    }
}
