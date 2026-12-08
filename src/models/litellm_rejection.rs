// this file is @generated

/// A payload not billed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LitellmRejection {
    /// Its position in the batch.
    pub index: i64,

    pub message: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LitellmRejection {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(index: i64, message: impl Into<String>) -> Self {
        Self {
            index,
            message: message.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LitellmRejection {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("index")?;
        let field_1 = fields.required("message")?;
        let rest = fields.rest()?;
        Ok(Self {
            index: field_0,
            message: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LitellmRejection {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("index", &self.index)?;
        out.put("message", &self.message)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LitellmRejection {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LitellmRejection {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
