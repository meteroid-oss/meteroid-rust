// this file is @generated

/// A change to an event, queued: metering applies it asynchronously, in order with the event's
/// other copies.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EventChangeResponse {
    /// RFC 3339 stamp of the queued change, with nanoseconds. Changes to the same event resolve by
    /// this stamp: the latest wins.
    pub ingested_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EventChangeResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(ingested_at: chrono::DateTime<chrono::Utc>) -> Self {
        Self {
            ingested_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EventChangeResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("ingested_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            ingested_at: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EventChangeResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("ingested_at", &self.ingested_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EventChangeResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EventChangeResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
