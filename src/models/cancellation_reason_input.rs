// this file is @generated

/// The reason the customer gives.
#[derive(Clone, Debug, PartialEq)]
pub struct CancellationReasonInput {
    /// What the customer wrote, at most 2000 characters.
    pub comment: Option<Option<String>>,

    /// One of the session's `reasons`.
    pub reason: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellationReasonInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            comment: None,
            reason: reason.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `comment`.
    #[must_use]
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.comment = Some(Some(comment.into()));
        self
    }

    /// Sends `comment` as `null`, clearing it.
    #[must_use]
    pub fn clear_comment(mut self) -> Self {
        self.comment = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CancellationReasonInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("comment")?;
        let field_1 = fields.required("reason")?;
        let rest = fields.rest()?;
        Ok(Self {
            comment: field_0,
            reason: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancellationReasonInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "comment", &self.comment)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellationReasonInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellationReasonInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
