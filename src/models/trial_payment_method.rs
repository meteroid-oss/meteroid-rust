// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Whether sign-up, checkout and the pricing page ask for a payment method to start the trial:
/// `required` or `optional`. A subscription's activation decides for itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TrialPaymentMethod {
    Required,
    Optional,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TrialPaymentMethod {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Required => "required",
            Self::Optional => "optional",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TrialPaymentMethod {
    fn from(value: &str) -> Self {
        match value {
            "required" => Self::Required,
            "optional" => Self::Optional,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TrialPaymentMethod {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TrialPaymentMethod {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TrialPaymentMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TrialPaymentMethod {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TrialPaymentMethod {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TrialPaymentMethod {
    fn encode(&self) -> String {
        self.to_string()
    }
}
