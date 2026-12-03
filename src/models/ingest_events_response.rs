// this file is @generated
use super::ingest_failure::IngestFailure;

#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct IngestEventsResponse {
    /// Events that failed to ingest. Omitted when no failures.
    pub failures: Option<Vec<IngestFailure>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IngestEventsResponse {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            failures: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for IngestEventsResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("failures")?;
        let rest = fields.rest()?;
        Ok(Self {
            failures: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IngestEventsResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "failures", &self.failures)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IngestEventsResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IngestEventsResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
