// this file is @generated

/// One rule the document did not satisfy, in the standard's own vocabulary.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EInvoicingFinding {
    pub hint: Option<String>,

    pub message: String,

    /// The rule identifier — "BR-11", "PEPPOL-EN16931-R003".
    pub rule: String,

    /// The business term path it is about — "BG-8/BT-55".
    pub term: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EInvoicingFinding {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        message: impl Into<String>,
        rule: impl Into<String>,
        term: impl Into<String>,
    ) -> Self {
        Self {
            hint: None,
            message: message.into(),
            rule: rule.into(),
            term: term.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EInvoicingFinding {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("hint")?;
        let field_1 = fields.required("message")?;
        let field_2 = fields.required("rule")?;
        let field_3 = fields.required("term")?;
        let rest = fields.rest()?;
        Ok(Self {
            hint: field_0,
            message: field_1,
            rule: field_2,
            term: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EInvoicingFinding {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "hint", &self.hint)?;
        out.put("message", &self.message)?;
        out.put("rule", &self.rule)?;
        out.put("term", &self.term)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EInvoicingFinding {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EInvoicingFinding {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
