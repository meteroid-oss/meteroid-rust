// this file is @generated

/// The files of an issued document.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DocumentFiles {
    /// The PDF is ready: `GET …/pdf`. Generated after the document is issued, so not at once.
    pub pdf: bool,

    /// The structured e-invoice (EN 16931 XML) is ready: `GET …/xml`.
    pub xml: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DocumentFiles {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(pdf: bool, xml: bool) -> Self {
        Self {
            pdf,
            xml,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DocumentFiles {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("pdf")?;
        let field_1 = fields.required("xml")?;
        let rest = fields.rest()?;
        Ok(Self {
            pdf: field_0,
            xml: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DocumentFiles {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("pdf", &self.pdf)?;
        out.put("xml", &self.xml)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DocumentFiles {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DocumentFiles {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
