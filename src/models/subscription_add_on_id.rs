// this file is @generated
/// An id in its prefixed form, `sub_add_` and base62.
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
pub struct SubscriptionAddOnId(String);

impl SubscriptionAddOnId {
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

impl std::ops::Deref for SubscriptionAddOnId {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for SubscriptionAddOnId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for SubscriptionAddOnId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SubscriptionAddOnId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for SubscriptionAddOnId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for SubscriptionAddOnId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for SubscriptionAddOnId {
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<&SubscriptionAddOnId> for SubscriptionAddOnId {
    fn from(value: &SubscriptionAddOnId) -> Self {
        value.clone()
    }
}

impl From<SubscriptionAddOnId> for String {
    fn from(value: SubscriptionAddOnId) -> Self {
        value.0
    }
}

impl PartialEq<str> for SubscriptionAddOnId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for SubscriptionAddOnId {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for SubscriptionAddOnId {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl crate::request::QueryParamValue for SubscriptionAddOnId {
    fn encode(&self) -> String {
        self.0.clone()
    }
}
