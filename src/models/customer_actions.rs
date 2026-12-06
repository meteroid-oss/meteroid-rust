// this file is @generated

/// What the customer may do from the quote's page; each true when left out. Restricting any
/// needs advanced quoting.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomerActions {
    pub change_requests: Option<bool>,

    pub decline: Option<bool>,

    pub questions: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerActions {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            change_requests: None,
            decline: None,
            questions: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `change_requests`.
    #[must_use]
    pub fn change_requests(mut self, change_requests: impl Into<bool>) -> Self {
        self.change_requests = Some(change_requests.into());
        self
    }

    /// Sets `decline`.
    #[must_use]
    pub fn decline(mut self, decline: impl Into<bool>) -> Self {
        self.decline = Some(decline.into());
        self
    }

    /// Sets `questions`.
    #[must_use]
    pub fn questions(mut self, questions: impl Into<bool>) -> Self {
        self.questions = Some(questions.into());
        self
    }
}

impl crate::models::codec::Decode for CustomerActions {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("change_requests")?;
        let field_1 = fields.optional("decline")?;
        let field_2 = fields.optional("questions")?;
        let rest = fields.rest()?;
        Ok(Self {
            change_requests: field_0,
            decline: field_1,
            questions: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerActions {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "change_requests", &self.change_requests)?;
        crate::models::codec::put_some(out, "decline", &self.decline)?;
        crate::models::codec::put_some(out, "questions", &self.questions)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerActions {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerActions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
