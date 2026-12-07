// this file is @generated
use super::field_error_code::FieldErrorCode;

/// A field the request was refused for.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FieldError {
    /// Why the field is refused.
    pub code: FieldErrorCode,

    /// What is wrong with it, in English, for a person to read; it may change at any time.
    pub message: String,

    /// JSON pointer into the request body (`/charges/0/prices/1/model`), or the parameter or
    /// header name (`limit`, `Idempotency-Key`).
    pub path: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FieldError {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<FieldErrorCode>,
        message: impl Into<String>,
        path: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            path: path.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for FieldError {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("message")?;
        let field_2 = fields.required("path")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            message: field_1,
            path: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FieldError {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("message", &self.message)?;
        out.put("path", &self.path)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FieldError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FieldError {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
