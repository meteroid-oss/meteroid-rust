// this file is @generated
use super::ingest_rejection::IngestRejection;

/// What became of a batch: every event not in `rejected` is accepted.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IngestEventsResult {
    /// How many events were accepted. A copy of an event already received counts: it is
    /// ignored when stored.
    pub accepted: i64,

    /// The events rejected, in the batch's order; empty when none is.
    pub rejected: Vec<IngestRejection>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IngestEventsResult {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(accepted: i64, rejected: Vec<IngestRejection>) -> Self {
        Self {
            accepted,
            rejected,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for IngestEventsResult {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("accepted")?;
        let field_1 = fields.required("rejected")?;
        let rest = fields.rest()?;
        Ok(Self {
            accepted: field_0,
            rejected: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IngestEventsResult {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("accepted", &self.accepted)?;
        out.put("rejected", &self.rejected)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IngestEventsResult {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IngestEventsResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
