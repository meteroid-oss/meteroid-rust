// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The resource a definition applies to.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CustomPropertyEntity {
    Customer,
    Subscription,
    Invoice,
    CreditNote,
    Quote,
    Feature,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CustomPropertyEntity {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Customer => "customer",
            Self::Subscription => "subscription",
            Self::Invoice => "invoice",
            Self::CreditNote => "credit_note",
            Self::Quote => "quote",
            Self::Feature => "feature",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CustomPropertyEntity {
    fn from(value: &str) -> Self {
        match value {
            "customer" => Self::Customer,
            "subscription" => Self::Subscription,
            "invoice" => Self::Invoice,
            "credit_note" => Self::CreditNote,
            "quote" => Self::Quote,
            "feature" => Self::Feature,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CustomPropertyEntity {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CustomPropertyEntity {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CustomPropertyEntity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CustomPropertyEntity {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CustomPropertyEntity {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CustomPropertyEntity {
    fn encode(&self) -> String {
        self.to_string()
    }
}
