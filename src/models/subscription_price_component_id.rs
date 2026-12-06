// this file is @generated
/// An id in its prefixed form, `sub_price_` and base62.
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
pub struct SubscriptionPriceComponentId(String);

impl SubscriptionPriceComponentId {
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

impl std::ops::Deref for SubscriptionPriceComponentId {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for SubscriptionPriceComponentId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for SubscriptionPriceComponentId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for SubscriptionPriceComponentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<String> for SubscriptionPriceComponentId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<&str> for SubscriptionPriceComponentId {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for SubscriptionPriceComponentId {
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<&SubscriptionPriceComponentId> for SubscriptionPriceComponentId {
    fn from(value: &SubscriptionPriceComponentId) -> Self {
        value.clone()
    }
}

impl From<SubscriptionPriceComponentId> for String {
    fn from(value: SubscriptionPriceComponentId) -> Self {
        value.0
    }
}

impl PartialEq<str> for SubscriptionPriceComponentId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for SubscriptionPriceComponentId {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for SubscriptionPriceComponentId {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

impl crate::request::QueryParamValue for SubscriptionPriceComponentId {
    fn encode(&self) -> String {
        self.0.clone()
    }
}
