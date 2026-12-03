// this file is @generated
use super::unattributed_metric_usage::UnattributedMetricUsage;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UnattributedUsageResponse {
    pub period_end: chrono::NaiveDate,

    pub period_start: chrono::NaiveDate,

    pub usage: Vec<UnattributedMetricUsage>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UnattributedUsageResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        period_end: chrono::NaiveDate,
        period_start: chrono::NaiveDate,
        usage: Vec<UnattributedMetricUsage>,
    ) -> Self {
        Self {
            period_end,
            period_start,
            usage,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UnattributedUsageResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("period_end")?;
        let field_1 = fields.required("period_start")?;
        let field_2 = fields.required("usage")?;
        let rest = fields.rest()?;
        Ok(Self {
            period_end: field_0,
            period_start: field_1,
            usage: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UnattributedUsageResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("period_end", &self.period_end)?;
        out.put("period_start", &self.period_start)?;
        out.put("usage", &self.usage)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UnattributedUsageResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UnattributedUsageResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
