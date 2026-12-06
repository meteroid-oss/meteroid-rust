// this file is @generated
use super::ingest_event::IngestEvent;

/// Events to ingest, 1 to 500 (the body 1 MB at most).
#[derive(Clone, Debug, PartialEq)]
pub struct IngestEvents {
    /// Accept timestamps up to 13 months in the past, not 24 hours. `false` by default.
    pub allow_backfilling: Option<bool>,

    /// Ingest the accepted events of a batch some events are rejected from, and answer which
    /// were. `false` by default: one rejected event refuses the whole batch (`422`).
    pub allow_partial_failures: Option<bool>,

    /// The events, 1 to 500.
    pub events: Vec<IngestEvent>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IngestEvents {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(events: Vec<IngestEvent>) -> Self {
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
        self.allow_backfilling = Some(allow_backfilling.into());
        self
    }

    /// Sets `allow_partial_failures`.
    #[must_use]
    pub fn allow_partial_failures(mut self, allow_partial_failures: impl Into<bool>) -> Self {
        self.allow_partial_failures = Some(allow_partial_failures.into());
        self
    }
}

impl crate::models::codec::Decode for IngestEvents {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("allow_backfilling")?;
        let field_1 = fields.optional("allow_partial_failures")?;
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

impl crate::models::codec::Encode for IngestEvents {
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

impl serde::Serialize for IngestEvents {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IngestEvents {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
