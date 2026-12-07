// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Which subscriptions promotional credit pays: any of the `customer`'s, or only the
/// `subscription` it is given on, ending with it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CreditScope {
    Customer,
    Subscription,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CreditScope {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Customer => "customer",
            Self::Subscription => "subscription",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CreditScope {
    fn from(value: &str) -> Self {
        match value {
            "customer" => Self::Customer,
            "subscription" => Self::Subscription,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CreditScope {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CreditScope {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CreditScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CreditScope {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CreditScope {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CreditScope {
    fn encode(&self) -> String {
        self.to_string()
    }
}
