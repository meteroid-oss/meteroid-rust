// this file is @generated
/// An id in its prefixed form, `tli_` and base62.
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
pub struct TimelineItemId(String);

impl TimelineItemId {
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

impl std::ops::Deref for TimelineItemId {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for TimelineItemId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for TimelineItemId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for TimelineItemId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for TimelineItemId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for TimelineItemId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for TimelineItemId {
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<&TimelineItemId> for TimelineItemId {
    fn from(value: &TimelineItemId) -> Self {
        value.clone()
    }
}

impl From<TimelineItemId> for String {
    fn from(value: TimelineItemId) -> Self {
        value.0
    }
}

impl PartialEq<str> for TimelineItemId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for TimelineItemId {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for TimelineItemId {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl crate::request::QueryParamValue for TimelineItemId {
    fn encode(&self) -> String {
        self.0.clone()
    }
}
