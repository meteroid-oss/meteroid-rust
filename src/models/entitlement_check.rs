// this file is @generated
use super::{
    config_value::ConfigValue, entitlement_check_feature::EntitlementCheckFeature,
    entitlement_check_limit::EntitlementCheckLimit,
    entitlement_check_period::EntitlementCheckPeriod,
    entitlement_check_reason::EntitlementCheckReason,
    entitlement_check_reason_type::EntitlementCheckReasonType,
    entitlement_level_state::EntitlementLevelState, usage_source::UsageSource,
};

/// Whether a customer may consume more of a feature now. Every level on the path must allow.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementCheck {
    pub allowed: bool,

    /// When the answer was given; while usage cannot be read, when the usage that answered was last
    /// counted.
    pub as_of: chrono::DateTime<chrono::Utc>,

    pub attributes_ignored: Vec<String>,

    /// True when the usage was read when checking.
    pub exact: bool,

    pub feature: EntitlementCheckFeature,

    /// Same as `allowed`.
    pub has_access: bool,

    /// `resource_omitted`: customer subscriptions answered while resource ones include the feature.
    pub hint: Option<String>,

    /// A limit that allows overage is exceeded by the request: access is granted, and billed.
    pub in_overage: bool,

    /// Deprecated: always 0.
    pub lag_ms: i64,

    pub levels: Vec<EntitlementLevelState>,

    pub limit: Option<rust_decimal::Decimal>,

    /// Deprecated: always empty. Customer-specific limits are entitlement overrides, reported in
    /// `used`, `limit` and `remaining`.
    pub limits: Vec<EntitlementCheckLimit>,

    /// True when a level is within 5% of its hard limit or past it (used against the limit). While
    /// true, check before every request and do not cache an answer that grants access.
    pub near_limit: bool,

    /// The current period of the limit's usage; absent for a limit counted by your app.
    pub period: Option<EntitlementCheckPeriod>,

    pub reason: EntitlementCheckReason,

    pub reason_type: Option<EntitlementCheckReasonType>,

    /// Units left before the limit, grace excluded; for a limit counted from a credit balance, the
    /// balance (`requested` is in credits).
    pub remaining: Option<rust_decimal::Decimal>,

    /// When to check again, in milliseconds.
    pub retry_after_ms: Option<i64>,

    pub usage_source: UsageSource,

    /// `used`, `limit`, `remaining` and `period` report the level that denies, else the feature's
    /// own. Absent without a limit.
    pub used: Option<rust_decimal::Decimal>,

    /// The value of a `VALUE` feature.
    pub value: Option<ConfigValue>,

    pub warnings: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementCheck {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        allowed: bool,
        as_of: chrono::DateTime<chrono::Utc>,
        attributes_ignored: Vec<String>,
        exact: bool,
        feature: EntitlementCheckFeature,
        has_access: bool,
        in_overage: bool,
        lag_ms: i64,
        levels: Vec<EntitlementLevelState>,
        limits: Vec<EntitlementCheckLimit>,
        near_limit: bool,
        reason: impl Into<EntitlementCheckReason>,
        usage_source: impl Into<UsageSource>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            allowed,
            as_of,
            attributes_ignored,
            exact,
            feature,
            has_access,
            hint: None,
            in_overage,
            lag_ms,
            levels,
            limit: None,
            limits,
            near_limit,
            period: None,
            reason: reason.into(),
            reason_type: None,
            remaining: None,
            retry_after_ms: None,
            usage_source: usage_source.into(),
            used: None,
            value: None,
            warnings,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementCheck {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("allowed")?;
        let field_1 = fields.required("as_of")?;
        let field_2 = fields.required("attributes_ignored")?;
        let field_3 = fields.required("exact")?;
        let field_4 = fields.required("feature")?;
        let field_5 = fields.required("has_access")?;
        let field_6 = fields.optional("hint")?;
        let field_7 = fields.required("in_overage")?;
        let field_8 = fields.required("lag_ms")?;
        let field_9 = fields.required("levels")?;
        let field_10 = fields.optional("limit")?;
        let field_11 = fields.required("limits")?;
        let field_12 = fields.required("near_limit")?;
        let field_13 = fields.optional("period")?;
        let field_14 = fields.required("reason")?;
        let field_15 = fields.optional("reason_type")?;
        let field_16 = fields.optional("remaining")?;
        let field_17 = fields.optional("retry_after_ms")?;
        let field_18 = fields.required("usage_source")?;
        let field_19 = fields.optional("used")?;
        let field_20 = fields.optional("value")?;
        let field_21 = fields.required("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            allowed: field_0,
            as_of: field_1,
            attributes_ignored: field_2,
            exact: field_3,
            feature: field_4,
            has_access: field_5,
            hint: field_6,
            in_overage: field_7,
            lag_ms: field_8,
            levels: field_9,
            limit: field_10,
            limits: field_11,
            near_limit: field_12,
            period: field_13,
            reason: field_14,
            reason_type: field_15,
            remaining: field_16,
            retry_after_ms: field_17,
            usage_source: field_18,
            used: field_19,
            value: field_20,
            warnings: field_21,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementCheck {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("allowed", &self.allowed)?;
        out.put("as_of", &self.as_of)?;
        out.put("attributes_ignored", &self.attributes_ignored)?;
        out.put("exact", &self.exact)?;
        out.put("feature", &self.feature)?;
        out.put("has_access", &self.has_access)?;
        crate::models::codec::put_some(out, "hint", &self.hint)?;
        out.put("in_overage", &self.in_overage)?;
        out.put("lag_ms", &self.lag_ms)?;
        out.put("levels", &self.levels)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("limits", &self.limits)?;
        out.put("near_limit", &self.near_limit)?;
        crate::models::codec::put_some(out, "period", &self.period)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::put_some(out, "reason_type", &self.reason_type)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "retry_after_ms", &self.retry_after_ms)?;
        out.put("usage_source", &self.usage_source)?;
        crate::models::codec::put_some(out, "used", &self.used)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        out.put("warnings", &self.warnings)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementCheck {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementCheck {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
