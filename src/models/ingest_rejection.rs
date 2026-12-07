// this file is @generated

/// An event a batch was ingested without.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IngestRejection {
    /// The `event_id` it was sent with.
    pub event_id: String,

    /// Its position in `events`.
    pub index: i64,

    /// Why it is rejected.
    pub message: String,

    /// A JSON pointer to what is refused: the event (`/events/3`) or one of its fields
    /// (`/events/3/customer`).
    pub path: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IngestRejection {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        event_id: impl Into<String>,
        index: i64,
        message: impl Into<String>,
        path: impl Into<String>,
    ) -> Self {
        Self {
            event_id: event_id.into(),
            index,
            message: message.into(),
            path: path.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for IngestRejection {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("event_id")?;
        let field_1 = fields.required("index")?;
        let field_2 = fields.required("message")?;
        let field_3 = fields.required("path")?;
        let rest = fields.rest()?;
        Ok(Self {
            event_id: field_0,
            index: field_1,
            message: field_2,
            path: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IngestRejection {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("event_id", &self.event_id)?;
        out.put("index", &self.index)?;
        out.put("message", &self.message)?;
        out.put("path", &self.path)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IngestRejection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IngestRejection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
