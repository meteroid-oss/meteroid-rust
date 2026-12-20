// this file is @generated
use super::litellm_rejection::LitellmRejection;

/// What became of a batch of LiteLLM logging payloads.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LitellmIngestResult {
    /// The calls billed, each one event per token class with tokens.
    pub calls: i64,

    /// The events accepted. A copy of an event already received counts: it is ignored when
    /// stored.
    pub events: i64,

    /// Payloads with nothing to bill: failed calls, calls LiteLLM answered from its cache, and
    /// calls with no tokens, units or cost.
    pub ignored: i64,

    pub rejected: Vec<LitellmRejection>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LitellmIngestResult {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(calls: i64, events: i64, ignored: i64, rejected: Vec<LitellmRejection>) -> Self {
        Self {
            calls,
            events,
            ignored,
            rejected,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LitellmIngestResult {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("calls")?;
        let field_1 = fields.required("events")?;
        let field_2 = fields.required("ignored")?;
        let field_3 = fields.required("rejected")?;
        let rest = fields.rest()?;
        Ok(Self {
            calls: field_0,
            events: field_1,
            ignored: field_2,
            rejected: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LitellmIngestResult {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("calls", &self.calls)?;
        out.put("events", &self.events)?;
        out.put("ignored", &self.ignored)?;
        out.put("rejected", &self.rejected)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LitellmIngestResult {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LitellmIngestResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
