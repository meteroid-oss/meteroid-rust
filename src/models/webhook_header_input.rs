// this file is @generated

/// A header to send with every delivery. A sensitive one is write-only; in a patch, one sent
/// without a value keeps the value it has.
#[derive(Clone, Debug, PartialEq)]
pub struct WebhookHeaderInput {
    /// The header's name, unique ignoring case. Meteroid sets `webhook-*`, `svix-*`,
    /// `proxy-*`, `content-type`, `user-agent` and the connection's headers (`host`,
    /// `content-length`…): those are refused.
    pub name: String,

    /// Write-only: its value is stored encrypted and never read back.
    pub sensitive: Option<bool>,

    /// Its value, without a line break. Required, but on a sensitive header of a patch, where
    /// leaving it out keeps the value it has.
    pub value: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WebhookHeaderInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            sensitive: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `sensitive`.
    #[must_use]
    pub fn sensitive(mut self, sensitive: impl Into<bool>) -> Self {
        self.sensitive = Some(sensitive.into());
        self
    }

    /// Sets `value`.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(Some(value.into()));
        self
    }

    /// Sends `value` as `null`, clearing it.
    #[must_use]
    pub fn clear_value(mut self) -> Self {
        self.value = Some(None);
        self
    }
}

impl crate::models::codec::Decode for WebhookHeaderInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("name")?;
        let field_1 = fields.optional("sensitive")?;
        let field_2 = fields.nullable("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            sensitive: field_1,
            value: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WebhookHeaderInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "sensitive", &self.sensitive)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WebhookHeaderInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WebhookHeaderInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
