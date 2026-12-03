// this file is @generated
/// An id in its prefixed form, `ulim_` and base62.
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
pub struct UsageLimitId(String);

impl UsageLimitId {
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

impl std::ops::Deref for UsageLimitId {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for UsageLimitId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for UsageLimitId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for UsageLimitId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for UsageLimitId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for UsageLimitId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for UsageLimitId {
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<&UsageLimitId> for UsageLimitId {
    fn from(value: &UsageLimitId) -> Self {
        value.clone()
    }
}

impl From<UsageLimitId> for String {
    fn from(value: UsageLimitId) -> Self {
        value.0
    }
}

impl PartialEq<str> for UsageLimitId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for UsageLimitId {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for UsageLimitId {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl crate::request::QueryParamValue for UsageLimitId {
    fn encode(&self) -> String {
        self.0.clone()
    }
}
