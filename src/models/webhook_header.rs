// this file is @generated

/// A header sent with every delivery. A sensitive one never reads its value back: `set` says
/// whether it has one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WebhookHeader {
    /// The header's name, as sent.
    pub name: String,

    /// Write-only: its value is stored encrypted and never read back.
    pub sensitive: bool,

    /// Whether it has a value. A sensitive header without one keeps the endpoint from being
    /// enabled (`needs_setup`).
    pub set: bool,

    /// Its value; absent on a sensitive header.
    pub value: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WebhookHeader {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>, sensitive: bool, set: bool) -> Self {
        Self {
            name: name.into(),
            sensitive,
            set,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WebhookHeader {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("name")?;
        let field_1 = fields.required("sensitive")?;
        let field_2 = fields.required("set")?;
        let field_3 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            sensitive: field_1,
            set: field_2,
            value: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WebhookHeader {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("name", &self.name)?;
        out.put("sensitive", &self.sensitive)?;
        out.put("set", &self.set)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WebhookHeader {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WebhookHeader {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
