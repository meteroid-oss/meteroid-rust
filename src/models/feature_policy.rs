// this file is @generated
use super::{
    policy_at_limit::PolicyAtLimit, policy_period::PolicyPeriod, policy_resets::PolicyResets,
};

/// A limit's policy. A limit counted by your app never resets and is `DENY_NEW`.
#[derive(Clone, Debug, PartialEq)]
pub struct FeaturePolicy {
    pub at_limit: PolicyAtLimit,

    pub grace_pct: Option<i32>,

    /// `CALENDAR`, `FIXED` and `SLIDING` only.
    pub period: Option<PolicyPeriod>,

    pub resets: PolicyResets,

    /// Percents of the limit at which an alert is sent, ascending.
    pub thresholds: Option<Vec<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FeaturePolicy {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(at_limit: impl Into<PolicyAtLimit>, resets: impl Into<PolicyResets>) -> Self {
        Self {
            at_limit: at_limit.into(),
            grace_pct: None,
            period: None,
            resets: resets.into(),
            thresholds: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `grace_pct`.
    #[must_use]
    pub fn grace_pct(mut self, grace_pct: impl Into<i32>) -> Self {
        self.grace_pct = Some(grace_pct.into());
        self
    }

    /// Sets `period`.
    #[must_use]
    pub fn period(mut self, period: impl Into<PolicyPeriod>) -> Self {
        self.period = Some(period.into());
        self
    }

    /// Sets `thresholds`.
    #[must_use]
    pub fn thresholds(mut self, thresholds: impl Into<Vec<i32>>) -> Self {
        self.thresholds = Some(thresholds.into());
        self
    }
}

impl crate::models::codec::Decode for FeaturePolicy {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("at_limit")?;
        let field_1 = fields.optional("grace_pct")?;
        let field_2 = fields.optional("period")?;
        let field_3 = fields.required("resets")?;
        let field_4 = fields.optional("thresholds")?;
        let rest = fields.rest()?;
        Ok(Self {
            at_limit: field_0,
            grace_pct: field_1,
            period: field_2,
            resets: field_3,
            thresholds: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FeaturePolicy {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("at_limit", &self.at_limit)?;
        crate::models::codec::put_some(out, "grace_pct", &self.grace_pct)?;
        crate::models::codec::put_some(out, "period", &self.period)?;
        out.put("resets", &self.resets)?;
        crate::models::codec::put_some(out, "thresholds", &self.thresholds)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FeaturePolicy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FeaturePolicy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
