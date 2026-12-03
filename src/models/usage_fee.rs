// this file is @generated
use super::{
    billable_metric_id::BillableMetricId, fee_credit_unit::FeeCreditUnit,
    usage_pricing_model::UsagePricingModel,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageFee {
    /// Set when the usage is priced in a credit unit: the model's amounts are then numbers of
    /// credits, drawn from the customer's balance in that unit before anything is billed in
    /// money. Taken from the plan; read-only here.
    pub credit_unit: Option<FeeCreditUnit>,

    pub metric_id: BillableMetricId,

    pub model: UsagePricingModel,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        metric_id: impl Into<BillableMetricId>,
        model: impl Into<UsagePricingModel>,
    ) -> Self {
        Self {
            credit_unit: None,
            metric_id: metric_id.into(),
            model: model.into(),
            r#type: "USAGE".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("credit_unit")?;
        let field_1 = fields.required("metric_id")?;
        let field_2 = fields.required("model")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_unit: field_0,
            metric_id: field_1,
            model: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        out.put("metric_id", &self.metric_id)?;
        out.put("model", &self.model)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
