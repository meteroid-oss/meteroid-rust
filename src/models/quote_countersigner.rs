// this file is @generated

/// Someone on the seller's side who signs after the customer.
#[derive(Clone, Debug, PartialEq)]
pub struct QuoteCountersigner {
    /// Signed on the seller's behalf as soon as the customer has signed.
    pub automatic: Option<bool>,

    pub email: String,

    pub name: String,

    pub title: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteCountersigner {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            automatic: None,
            email: email.into(),
            name: name.into(),
            title: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `automatic`.
    #[must_use]
    pub fn automatic(mut self, automatic: impl Into<bool>) -> Self {
        self.automatic = Some(automatic.into());
        self
    }

    /// Sets `title`.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

impl crate::models::codec::Decode for QuoteCountersigner {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("automatic")?;
        let field_1 = fields.required("email")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.optional("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            automatic: field_0,
            email: field_1,
            name: field_2,
            title: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteCountersigner {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "automatic", &self.automatic)?;
        out.put("email", &self.email)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteCountersigner {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteCountersigner {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
