// this file is @generated

/// Why converting the accepted quote into its subscription failed, until it converts.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConversionError {
    pub failed_at: chrono::DateTime<chrono::Utc>,

    pub message: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ConversionError {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(failed_at: chrono::DateTime<chrono::Utc>, message: impl Into<String>) -> Self {
        Self {
            failed_at,
            message: message.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ConversionError {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("failed_at")?;
        let field_1 = fields.required("message")?;
        let rest = fields.rest()?;
        Ok(Self {
            failed_at: field_0,
            message: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ConversionError {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("failed_at", &self.failed_at)?;
        out.put("message", &self.message)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ConversionError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ConversionError {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
