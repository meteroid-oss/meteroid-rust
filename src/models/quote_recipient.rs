// this file is @generated

/// Someone on the customer's side who signs the quote.
#[derive(Clone, Debug, PartialEq)]
pub struct QuoteRecipient {
    pub email: String,

    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteRecipient {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteRecipient {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("email")?;
        let field_1 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            email: field_0,
            name: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteRecipient {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("email", &self.email)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteRecipient {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteRecipient {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
