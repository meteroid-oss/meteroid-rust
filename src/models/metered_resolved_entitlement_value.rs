// this file is @generated
use super::{
    billable_metric_id::BillableMetricId, entitlement_overage_behavior::EntitlementOverageBehavior,
    reset_period::ResetPeriod,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeteredResolvedEntitlementValue {
    pub enabled: bool,

    /// `BLOCK` only: usage allowed beyond the limit before it is refused, in percent of it.
    pub grace_pct: Option<i32>,

    /// Event property the limit applies to separately; usage is then the largest value's.
    pub group_by: Option<String>,

    pub limit: Option<rust_decimal::Decimal>,

    pub metric_id: BillableMetricId,

    /// What happens at the limit.
    pub overage_behavior: Option<EntitlementOverageBehavior>,

    pub reset_period: ResetPeriod,

    /// Percents of the limit at which an alert is sent, ascending.
    pub thresholds: Option<Vec<i32>>,

    pub r#type: String,

    /// Deprecated: the lowest of `thresholds`.
    pub warning_threshold_pct: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeteredResolvedEntitlementValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        enabled: bool,
        metric_id: impl Into<BillableMetricId>,
        reset_period: impl Into<ResetPeriod>,
    ) -> Self {
        Self {
            enabled,
            grace_pct: None,
            group_by: None,
            limit: None,
            metric_id: metric_id.into(),
            overage_behavior: None,
            reset_period: reset_period.into(),
            thresholds: None,
            r#type: "METERED".into(),
            warning_threshold_pct: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MeteredResolvedEntitlementValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("enabled")?;
        let field_1 = fields.optional("grace_pct")?;
        let field_2 = fields.optional("group_by")?;
        let field_3 = fields.optional("limit")?;
        let field_4 = fields.required("metric_id")?;
        let field_5 = fields.optional("overage_behavior")?;
        let field_6 = fields.required("reset_period")?;
        let field_7 = fields.optional("thresholds")?;
        let field_8 = fields.required("type")?;
        let field_9 = fields.optional("warning_threshold_pct")?;
        let rest = fields.rest()?;
        Ok(Self {
            enabled: field_0,
            grace_pct: field_1,
            group_by: field_2,
            limit: field_3,
            metric_id: field_4,
            overage_behavior: field_5,
            reset_period: field_6,
            thresholds: field_7,
            r#type: field_8,
            warning_threshold_pct: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MeteredResolvedEntitlementValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("enabled", &self.enabled)?;
        crate::models::codec::put_some(out, "grace_pct", &self.grace_pct)?;
        crate::models::codec::put_some(out, "group_by", &self.group_by)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("metric_id", &self.metric_id)?;
        crate::models::codec::put_some(out, "overage_behavior", &self.overage_behavior)?;
        out.put("reset_period", &self.reset_period)?;
        crate::models::codec::put_some(out, "thresholds", &self.thresholds)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "warning_threshold_pct", &self.warning_threshold_pct)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeteredResolvedEntitlementValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeteredResolvedEntitlementValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
