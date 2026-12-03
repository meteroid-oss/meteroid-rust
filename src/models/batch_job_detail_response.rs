// this file is @generated
use super::{
    batch_job_id::BatchJobId, batch_job_status::BatchJobStatus, batch_job_type::BatchJobType,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchJobDetailResponse {
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub created_by: uuid::Uuid,

    pub error_csv_url: Option<String>,

    pub failed_items: i32,

    pub failure_count: i64,

    pub has_error_csv: bool,

    pub has_output: bool,

    pub id: BatchJobId,

    pub input_file_name: Option<String>,

    pub input_file_url: Option<String>,

    pub job_type: BatchJobType,

    pub output_url: Option<String>,

    pub processed_items: i32,

    pub status: BatchJobStatus,

    pub total_items: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BatchJobDetailResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        created_by: uuid::Uuid,
        failed_items: i32,
        failure_count: i64,
        has_error_csv: bool,
        has_output: bool,
        id: impl Into<BatchJobId>,
        job_type: impl Into<BatchJobType>,
        processed_items: i32,
        status: impl Into<BatchJobStatus>,
    ) -> Self {
        Self {
            completed_at: None,
            created_at,
            created_by,
            error_csv_url: None,
            failed_items,
            failure_count,
            has_error_csv,
            has_output,
            id: id.into(),
            input_file_name: None,
            input_file_url: None,
            job_type: job_type.into(),
            output_url: None,
            processed_items,
            status: status.into(),
            total_items: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for BatchJobDetailResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("completed_at")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("created_by")?;
        let field_3 = fields.optional("error_csv_url")?;
        let field_4 = fields.required("failed_items")?;
        let field_5 = fields.required("failure_count")?;
        let field_6 = fields.required("has_error_csv")?;
        let field_7 = fields.required("has_output")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.optional("input_file_name")?;
        let field_10 = fields.optional("input_file_url")?;
        let field_11 = fields.required("job_type")?;
        let field_12 = fields.optional("output_url")?;
        let field_13 = fields.required("processed_items")?;
        let field_14 = fields.required("status")?;
        let field_15 = fields.optional("total_items")?;
        let rest = fields.rest()?;
        Ok(Self {
            completed_at: field_0,
            created_at: field_1,
            created_by: field_2,
            error_csv_url: field_3,
            failed_items: field_4,
            failure_count: field_5,
            has_error_csv: field_6,
            has_output: field_7,
            id: field_8,
            input_file_name: field_9,
            input_file_url: field_10,
            job_type: field_11,
            output_url: field_12,
            processed_items: field_13,
            status: field_14,
            total_items: field_15,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BatchJobDetailResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "completed_at", &self.completed_at)?;
        out.put("created_at", &self.created_at)?;
        out.put("created_by", &self.created_by)?;
        crate::models::codec::put_some(out, "error_csv_url", &self.error_csv_url)?;
        out.put("failed_items", &self.failed_items)?;
        out.put("failure_count", &self.failure_count)?;
        out.put("has_error_csv", &self.has_error_csv)?;
        out.put("has_output", &self.has_output)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "input_file_name", &self.input_file_name)?;
        crate::models::codec::put_some(out, "input_file_url", &self.input_file_url)?;
        out.put("job_type", &self.job_type)?;
        crate::models::codec::put_some(out, "output_url", &self.output_url)?;
        out.put("processed_items", &self.processed_items)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "total_items", &self.total_items)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BatchJobDetailResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BatchJobDetailResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
