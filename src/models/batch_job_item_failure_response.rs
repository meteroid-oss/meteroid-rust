// this file is @generated
use super::batch_job_chunk_id::BatchJobChunkId;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BatchJobItemFailureResponse {
    pub chunk_id: BatchJobChunkId,

    pub id: uuid::Uuid,

    pub item_identifier: Option<String>,

    pub item_index: i32,

    pub reason: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BatchJobItemFailureResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        chunk_id: impl Into<BatchJobChunkId>,
        id: uuid::Uuid,
        item_index: i32,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            chunk_id: chunk_id.into(),
            id,
            item_identifier: None,
            item_index,
            reason: reason.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for BatchJobItemFailureResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("chunk_id")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.optional("item_identifier")?;
        let field_3 = fields.required("item_index")?;
        let field_4 = fields.required("reason")?;
        let rest = fields.rest()?;
        Ok(Self {
            chunk_id: field_0,
            id: field_1,
            item_identifier: field_2,
            item_index: field_3,
            reason: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BatchJobItemFailureResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("chunk_id", &self.chunk_id)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "item_identifier", &self.item_identifier)?;
        out.put("item_index", &self.item_index)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BatchJobItemFailureResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BatchJobItemFailureResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
