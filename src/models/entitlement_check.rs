// this file is @generated
use super::{
    check_hint::CheckHint, check_level::CheckLevel, check_reason::CheckReason,
    check_reason_type::CheckReasonType, entitlement_value::EntitlementValue,
    feature_ref::FeatureRef, spend_limit_reached::SpendLimitReached, usage_source::UsageSource,
};

/// Whether the customer may use `requested` more of a feature now: every level must allow.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementCheck {
    pub allowed: bool,

    /// When the usage the answer uses was counted: now, or, while usage cannot be read, the
    /// last live count (`usage_source: live`).
    pub as_of: chrono::DateTime<chrono::Utc>,

    /// Attributes the request asserted that the stored resource holds other values of: the
    /// stored ones were used.
    pub attributes_ignored: Vec<String>,

    pub feature: FeatureRef,

    pub hint: Option<CheckHint>,

    /// The request goes past a limit that allows usage past it and bills it: allowed, and billed.
    pub in_overage: bool,

    /// The primary level first.
    pub levels: Vec<CheckLevel>,

    pub limit: Option<rust_decimal::Decimal>,

    /// A level is within 5% of a limit that refuses, or past it: check before every use, and do
    /// not cache an answer that allows.
    pub near_limit: bool,

    /// Absent when allowed.
    pub reason: Option<CheckReason>,

    pub reason_type: Option<CheckReasonType>,

    /// Left before the limit, not counting its grace; on a limit counted from credits, the
    /// balance `requested` (in credits) is weighed against.
    pub remaining: Option<rust_decimal::Decimal>,

    /// When a refusal may lift: the latest reset among the refusing levels when each is a limit
    /// that resets, or 30 seconds ahead when usage could not be read.
    pub retry_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The customer's spend limits whose usage charges reached their amount. They never make
    /// the check refuse: stopping usage at a limit whose `action` is `stop` is up to you.
    pub spend_limits_reached: Option<Vec<SpendLimitReached>>,

    pub usage_source: UsageSource,

    /// `used`, `limit` and `remaining` are the refusing level's, else the primary level's; absent
    /// without a limit.
    pub used: Option<rust_decimal::Decimal>,

    /// The primary level's value, capped by the other levels.
    pub value: Option<EntitlementValue>,

    /// `usage_unavailable`: a level's usage could not be read, its `used` is absent.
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
        feature: FeatureRef,
        in_overage: bool,
        levels: Vec<CheckLevel>,
        near_limit: bool,
        usage_source: impl Into<UsageSource>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            allowed,
            as_of,
            attributes_ignored,
            feature,
            hint: None,
            in_overage,
            levels,
            limit: None,
            near_limit,
            reason: None,
            reason_type: None,
            remaining: None,
            retry_at: None,
            spend_limits_reached: None,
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
        let field_3 = fields.required("feature")?;
        let field_4 = fields.optional("hint")?;
        let field_5 = fields.required("in_overage")?;
        let field_6 = fields.required("levels")?;
        let field_7 = fields.optional("limit")?;
        let field_8 = fields.required("near_limit")?;
        let field_9 = fields.optional("reason")?;
        let field_10 = fields.optional("reason_type")?;
        let field_11 = fields.optional("remaining")?;
        let field_12 = fields.optional("retry_at")?;
        let field_13 = fields.optional("spend_limits_reached")?;
        let field_14 = fields.required("usage_source")?;
        let field_15 = fields.optional("used")?;
        let field_16 = fields.optional("value")?;
        let field_17 = fields.required("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            allowed: field_0,
            as_of: field_1,
            attributes_ignored: field_2,
            feature: field_3,
            hint: field_4,
            in_overage: field_5,
            levels: field_6,
            limit: field_7,
            near_limit: field_8,
            reason: field_9,
            reason_type: field_10,
            remaining: field_11,
            retry_at: field_12,
            spend_limits_reached: field_13,
            usage_source: field_14,
            used: field_15,
            value: field_16,
            warnings: field_17,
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
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "hint", &self.hint)?;
        out.put("in_overage", &self.in_overage)?;
        out.put("levels", &self.levels)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("near_limit", &self.near_limit)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "reason_type", &self.reason_type)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "retry_at", &self.retry_at)?;
        crate::models::codec::put_some(out, "spend_limits_reached", &self.spend_limits_reached)?;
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
