// this file is @generated
use super::{field_error::FieldError, problem_code::ProblemCode};

/// An RFC 9457 problem: every v2 error answers one, as `application/problem+json`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Problem {
    /// What went wrong; branch on it, not on `title` or `detail`.
    pub code: ProblemCode,

    /// What went wrong with this request, in English, for a person to read; it may change at any
    /// time.
    pub detail: Option<String>,

    /// The fields refused, each at its path; absent when the problem is not a field's.
    pub errors: Option<Vec<FieldError>>,

    /// With `written_not_read_back` or `idempotency_response_not_kept`: the resource the write
    /// made or changed, when it named one.
    pub id: Option<String>,

    /// The id of the request, as in the `Request-Id` header: quote it to support.
    pub request_id: Option<String>,

    /// The HTTP status of the response.
    pub status: i32,

    /// A short summary of the kind of problem, the same for every problem of its `code`.
    pub title: String,

    /// A URI naming the kind of problem, documented per `code`:
    /// `https://docs.meteroid.com/api/v2/errors/``.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Problem {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<ProblemCode>,
        status: i32,
        title: impl Into<String>,
        r#type: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            detail: None,
            errors: None,
            id: None,
            request_id: None,
            status,
            title: title.into(),
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Problem {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.optional("detail")?;
        let field_2 = fields.optional("errors")?;
        let field_3 = fields.optional("id")?;
        let field_4 = fields.optional("request_id")?;
        let field_5 = fields.required("status")?;
        let field_6 = fields.required("title")?;
        let field_7 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            detail: field_1,
            errors: field_2,
            id: field_3,
            request_id: field_4,
            status: field_5,
            title: field_6,
            r#type: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Problem {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "detail", &self.detail)?;
        crate::models::codec::put_some(out, "errors", &self.errors)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        crate::models::codec::put_some(out, "request_id", &self.request_id)?;
        out.put("status", &self.status)?;
        out.put("title", &self.title)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Problem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Problem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
