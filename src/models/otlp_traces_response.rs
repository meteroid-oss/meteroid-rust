// this file is @generated
/// The document's schema only: an OTLP `ExportTraceServiceResponse`.
#[derive(
    Clone,
    Debug,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    serde::Deserialize,
    serde::Serialize,
)]
#[serde(transparent)]
pub struct OtlpTracesResponse(String);

impl OtlpTracesResponse {
    /// The value, as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The value as a `String`.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl std::ops::Deref for OtlpTracesResponse {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for OtlpTracesResponse {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for OtlpTracesResponse {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for OtlpTracesResponse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for OtlpTracesResponse {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for OtlpTracesResponse {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for OtlpTracesResponse {
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<&OtlpTracesResponse> for OtlpTracesResponse {
    fn from(value: &OtlpTracesResponse) -> Self {
        value.clone()
    }
}

impl From<OtlpTracesResponse> for String {
    fn from(value: OtlpTracesResponse) -> Self {
        value.0
    }
}

impl PartialEq<str> for OtlpTracesResponse {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for OtlpTracesResponse {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for OtlpTracesResponse {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl crate::request::QueryParamValue for OtlpTracesResponse {
    fn encode(&self) -> String {
        self.0.clone()
    }
}
