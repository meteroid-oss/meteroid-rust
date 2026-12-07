// this file is @generated
use super::section_placement::SectionPlacement;

/// A free-text block of the document, in Markdown.
#[derive(Clone, Debug, PartialEq)]
pub struct QuoteSection {
    pub body: String,

    pub placement: Option<SectionPlacement>,

    pub title: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteSection {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(body: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            body: body.into(),
            placement: None,
            title: title.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `placement`.
    #[must_use]
    pub fn placement(mut self, placement: impl Into<SectionPlacement>) -> Self {
        self.placement = Some(placement.into());
        self
    }
}

impl crate::models::codec::Decode for QuoteSection {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("body")?;
        let field_1 = fields.optional("placement")?;
        let field_2 = fields.required("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            body: field_0,
            placement: field_1,
            title: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteSection {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("body", &self.body)?;
        crate::models::codec::put_some(out, "placement", &self.placement)?;
        out.put("title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteSection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteSection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
