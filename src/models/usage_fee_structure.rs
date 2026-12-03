// this file is @generated
use super::{billable_metric_id::BillableMetricId, usage_model_enum::UsageModelEnum};

#[derive(Clone, Debug, PartialEq)]
pub struct UsageFeeStructure {
    pub metric_id: BillableMetricId,

    pub model: UsageModelEnum,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageFeeStructure {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(metric_id: impl Into<BillableMetricId>, model: impl Into<UsageModelEnum>) -> Self {
        Self {
            metric_id: metric_id.into(),
            model: model.into(),
            r#type: "USAGE".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageFeeStructure {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("metric_id")?;
        let field_1 = fields.required("model")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            metric_id: field_0,
            model: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageFeeStructure {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("metric_id", &self.metric_id)?;
        out.put("model", &self.model)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageFeeStructure {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageFeeStructure {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
