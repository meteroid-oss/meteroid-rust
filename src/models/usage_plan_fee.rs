// this file is @generated
use super::{
    billable_metric_id::BillableMetricId, billing_period_enum::BillingPeriodEnum,
    plan_fee_credit_unit::PlanFeeCreditUnit, plan_usage_pricing_model::PlanUsagePricingModel,
};

/// Usage-based fee
#[derive(Clone, Debug, PartialEq)]
pub struct UsagePlanFee {
    pub cadence: BillingPeriodEnum,

    /// Prices the usage in a credit unit: `pricing` amounts are then numbers of credits, drawn
    /// from the customer's balance in that unit before anything is billed in money. Absent prices
    /// the usage in the plan currency. A replacement (`PUT`) must send it again to keep it.
    pub credit_unit: Option<PlanFeeCreditUnit>,

    pub metric_id: BillableMetricId,

    pub pricing: PlanUsagePricingModel,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsagePlanFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        cadence: impl Into<BillingPeriodEnum>,
        metric_id: impl Into<BillableMetricId>,
        pricing: impl Into<PlanUsagePricingModel>,
    ) -> Self {
        Self {
            cadence: cadence.into(),
            credit_unit: None,
            metric_id: metric_id.into(),
            pricing: pricing.into(),
            r#type: "USAGE".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `credit_unit`.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<PlanFeeCreditUnit>) -> Self {
        self.credit_unit = Some(credit_unit.into());
        self
    }
}

impl crate::models::codec::Decode for UsagePlanFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cadence")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.required("metric_id")?;
        let field_3 = fields.required("pricing")?;
        let field_4 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            cadence: field_0,
            credit_unit: field_1,
            metric_id: field_2,
            pricing: field_3,
            r#type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsagePlanFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("cadence", &self.cadence)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        out.put("metric_id", &self.metric_id)?;
        out.put("pricing", &self.pricing)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsagePlanFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsagePlanFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
