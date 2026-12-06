// this file is @generated

/// Who to send the quote to: every recipient and manual countersigner when `recipient` is left
/// out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SendQuote {
    /// Added to the email.
    pub message: Option<Option<String>>,

    /// One recipient's or countersigner's email.
    pub recipient: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SendQuote {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            message: None,
            recipient: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `message`.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(Some(message.into()));
        self
    }

    /// Sends `message` as `null`, clearing it.
    #[must_use]
    pub fn clear_message(mut self) -> Self {
        self.message = Some(None);
        self
    }

    /// Sets `recipient`.
    #[must_use]
    pub fn recipient(mut self, recipient: impl Into<String>) -> Self {
        self.recipient = Some(Some(recipient.into()));
        self
    }

    /// Sends `recipient` as `null`, clearing it.
    #[must_use]
    pub fn clear_recipient(mut self) -> Self {
        self.recipient = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SendQuote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("message")?;
        let field_1 = fields.nullable("recipient")?;
        let rest = fields.rest()?;
        Ok(Self {
            message: field_0,
            recipient: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SendQuote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "message", &self.message)?;
        crate::models::codec::put_some(out, "recipient", &self.recipient)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SendQuote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SendQuote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
