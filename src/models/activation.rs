// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What starts the subscription: `on_start` its start date; `on_checkout` the customer's
/// checkout; `manual` an operator, from the dashboard or `POST /subscriptions/{id}/activate`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Activation {
    OnStart,
    OnCheckout,
    Manual,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Activation {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::OnStart => "on_start",
            Self::OnCheckout => "on_checkout",
            Self::Manual => "manual",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Activation {
    fn from(value: &str) -> Self {
        match value {
            "on_start" => Self::OnStart,
            "on_checkout" => Self::OnCheckout,
            "manual" => Self::Manual,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Activation {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Activation {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Activation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Activation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Activation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Activation {
    fn encode(&self) -> String {
        self.to_string()
    }
}
