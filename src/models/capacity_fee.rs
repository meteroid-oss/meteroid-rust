// this file is @generated
use super::{billable_metric_id::BillableMetricId, fee_credit_unit::FeeCreditUnit};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CapacityFee {
    /// Set when the overage is priced in a credit unit: `overage_rate` is then a number of
    /// credits, drawn from the customer's balance in that unit before anything is billed in
    /// money. Taken from the plan; read-only here.
    pub credit_unit: Option<FeeCreditUnit>,

    pub included: i64,

    pub metric_id: BillableMetricId,

    pub overage_rate: rust_decimal::Decimal,

    pub rate: rust_decimal::Decimal,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CapacityFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        included: i64,
        metric_id: impl Into<BillableMetricId>,
        overage_rate: rust_decimal::Decimal,
        rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            credit_unit: None,
            included,
            metric_id: metric_id.into(),
            overage_rate,
            rate,
            r#type: "CAPACITY".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CapacityFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("credit_unit")?;
        let field_1 = fields.required("included")?;
        let field_2 = fields.required("metric_id")?;
        let field_3 = fields.required("overage_rate")?;
        let field_4 = fields.required("rate")?;
        let field_5 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_unit: field_0,
            included: field_1,
            metric_id: field_2,
            overage_rate: field_3,
            rate: field_4,
            r#type: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CapacityFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        out.put("included", &self.included)?;
        out.put("metric_id", &self.metric_id)?;
        out.put("overage_rate", &self.overage_rate)?;
        out.put("rate", &self.rate)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CapacityFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CapacityFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
