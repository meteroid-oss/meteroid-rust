// this file is @generated
/// The document's schema only: an OTLP `ExportTraceServiceRequest`.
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
pub struct OtlpTraces(String);

impl OtlpTraces {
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

impl std::ops::Deref for OtlpTraces {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for OtlpTraces {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for OtlpTraces {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for OtlpTraces {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for OtlpTraces {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for OtlpTraces {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for OtlpTraces {
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<&OtlpTraces> for OtlpTraces {
    fn from(value: &OtlpTraces) -> Self {
        value.clone()
    }
}

impl From<OtlpTraces> for String {
    fn from(value: OtlpTraces) -> Self {
        value.0
    }
}

impl PartialEq<str> for OtlpTraces {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for OtlpTraces {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for OtlpTraces {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl crate::request::QueryParamValue for OtlpTraces {
    fn encode(&self) -> String {
        self.0.clone()
    }
}
