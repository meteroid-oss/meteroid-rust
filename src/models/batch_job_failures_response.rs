// this file is @generated
use super::batch_job_item_failure_response::BatchJobItemFailureResponse;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchJobFailuresResponse {
    pub data: Vec<BatchJobItemFailureResponse>,

    pub total_count: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BatchJobFailuresResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<BatchJobItemFailureResponse>, total_count: i64) -> Self {
        Self {
            data,
            total_count,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for BatchJobFailuresResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("data")?;
        let field_1 = fields.required("total_count")?;
        let rest = fields.rest()?;
        Ok(Self {
            data: field_0,
            total_count: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BatchJobFailuresResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        out.put("total_count", &self.total_count)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BatchJobFailuresResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BatchJobFailuresResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
