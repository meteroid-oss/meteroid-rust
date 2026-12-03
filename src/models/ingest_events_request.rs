// this file is @generated
use super::event::Event;

#[derive(Clone, Debug, PartialEq)]
pub struct IngestEventsRequest {
    /// Allow events with timestamps more than 1 day in the past, up to 13 months. Defaults to `false`.
    pub allow_backfilling: Option<Option<bool>>,

    /// Accept the batch even if some events fail validation. Defaults to `false`.
    /// When `true`, valid events are ingested and failures are reported in the response body.
    /// When `false` (default), any invalid event rejects the entire batch.
    pub allow_partial_failures: Option<Option<bool>>,

    /// 1–100 events per request.
    pub events: Vec<Event>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IngestEventsRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(events: Vec<Event>) -> Self {
        Self {
            allow_backfilling: None,
            allow_partial_failures: None,
            events,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `allow_backfilling`.
    #[must_use]
    pub fn allow_backfilling(mut self, allow_backfilling: impl Into<bool>) -> Self {
        self.allow_backfilling = Some(Some(allow_backfilling.into()));
        self
    }

    /// Sends `allow_backfilling` as `null`, clearing it.
    #[must_use]
    pub fn clear_allow_backfilling(mut self) -> Self {
        self.allow_backfilling = Some(None);
        self
    }

    /// Sets `allow_partial_failures`.
    #[must_use]
    pub fn allow_partial_failures(mut self, allow_partial_failures: impl Into<bool>) -> Self {
        self.allow_partial_failures = Some(Some(allow_partial_failures.into()));
        self
    }

    /// Sends `allow_partial_failures` as `null`, clearing it.
    #[must_use]
    pub fn clear_allow_partial_failures(mut self) -> Self {
        self.allow_partial_failures = Some(None);
        self
    }
}

impl crate::models::codec::Decode for IngestEventsRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("allow_backfilling")?;
        let field_1 = fields.nullable("allow_partial_failures")?;
        let field_2 = fields.required("events")?;
        let rest = fields.rest()?;
        Ok(Self {
            allow_backfilling: field_0,
            allow_partial_failures: field_1,
            events: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IngestEventsRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "allow_backfilling", &self.allow_backfilling)?;
        crate::models::codec::put_some(
            out,
            "allow_partial_failures",
            &self.allow_partial_failures,
        )?;
        out.put("events", &self.events)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IngestEventsRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IngestEventsRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
