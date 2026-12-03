// this file is @generated
/// An id in its prefixed form, `rses_` and base62.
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
pub struct RetentionSessionId(String);

impl RetentionSessionId {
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

impl std::ops::Deref for RetentionSessionId {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for RetentionSessionId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for RetentionSessionId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for RetentionSessionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for RetentionSessionId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for RetentionSessionId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for RetentionSessionId {
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<&RetentionSessionId> for RetentionSessionId {
    fn from(value: &RetentionSessionId) -> Self {
        value.clone()
    }
}

impl From<RetentionSessionId> for String {
    fn from(value: RetentionSessionId) -> Self {
        value.0
    }
}

impl PartialEq<str> for RetentionSessionId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for RetentionSessionId {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for RetentionSessionId {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl crate::request::QueryParamValue for RetentionSessionId {
    fn encode(&self) -> String {
        self.0.clone()
    }
}
