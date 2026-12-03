// this file is @generated
use super::{
    batch_job_id::BatchJobId, batch_job_status::BatchJobStatus, batch_job_type::BatchJobType,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchJobResponse {
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub created_by: uuid::Uuid,

    pub failed_items: i32,

    pub id: BatchJobId,

    pub input_file_name: Option<String>,

    pub job_type: BatchJobType,

    pub processed_items: i32,

    pub status: BatchJobStatus,

    pub total_items: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BatchJobResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: uuid::Uuid,
        failed_items: i32,
        id: impl Into<BatchJobId>,
        job_type: impl Into<BatchJobType>,
        processed_items: i32,
        status: impl Into<BatchJobStatus>,
    ) -> Self {
        Self {
            completed_at: None,
            created_at,
            created_by,
            failed_items,
            id: id.into(),
            input_file_name: None,
            job_type: job_type.into(),
            processed_items,
            status: status.into(),
            total_items: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for BatchJobResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("completed_at")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("created_by")?;
        let field_3 = fields.required("failed_items")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.optional("input_file_name")?;
        let field_6 = fields.required("job_type")?;
        let field_7 = fields.required("processed_items")?;
        let field_8 = fields.required("status")?;
        let field_9 = fields.optional("total_items")?;
        let rest = fields.rest()?;
        Ok(Self {
            completed_at: field_0,
            created_at: field_1,
            created_by: field_2,
            failed_items: field_3,
            id: field_4,
            input_file_name: field_5,
            job_type: field_6,
            processed_items: field_7,
            status: field_8,
            total_items: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BatchJobResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "completed_at", &self.completed_at)?;
        out.put("created_at", &self.created_at)?;
        out.put("created_by", &self.created_by)?;
        out.put("failed_items", &self.failed_items)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "input_file_name", &self.input_file_name)?;
        out.put("job_type", &self.job_type)?;
        out.put("processed_items", &self.processed_items)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "total_items", &self.total_items)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BatchJobResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BatchJobResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
