// this file is @generated

/// Who accepted the quote for the customer outside the portal (on paper, in another signing
/// tool): their signature, recorded in their name.
#[derive(Clone, Debug, PartialEq)]
pub struct AcceptQuote {
    pub email: String,

    /// 1 to 255 characters.
    pub name: String,

    /// How and where it was accepted (the signed document's reference), kept with the
    /// signature; 4,096 characters at most.
    pub note: Option<Option<String>>,

    pub title: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AcceptQuote {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            note: None,
            title: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `note`.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(Some(note.into()));
        self
    }

    /// Sends `note` as `null`, clearing it.
    #[must_use]
    pub fn clear_note(mut self) -> Self {
        self.note = Some(None);
        self
    }

    /// Sets `title`.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(Some(title.into()));
        self
    }

    /// Sends `title` as `null`, clearing it.
    #[must_use]
    pub fn clear_title(mut self) -> Self {
        self.title = Some(None);
        self
    }
}

impl crate::models::codec::Decode for AcceptQuote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("email")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.nullable("note")?;
        let field_3 = fields.nullable("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            email: field_0,
            name: field_1,
            note: field_2,
            title: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AcceptQuote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("email", &self.email)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "note", &self.note)?;
        crate::models::codec::put_some(out, "title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AcceptQuote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AcceptQuote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
