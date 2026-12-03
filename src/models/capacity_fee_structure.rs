// this file is @generated
use super::billable_metric_id::BillableMetricId;

#[derive(Clone, Debug, PartialEq)]
pub struct CapacityFeeStructure {
    pub metric_id: BillableMetricId,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CapacityFeeStructure {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(metric_id: impl Into<BillableMetricId>) -> Self {
        Self {
            metric_id: metric_id.into(),
            r#type: "CAPACITY".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CapacityFeeStructure {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("metric_id")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            metric_id: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CapacityFeeStructure {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("metric_id", &self.metric_id)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CapacityFeeStructure {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CapacityFeeStructure {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
