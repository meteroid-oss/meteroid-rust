// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Who set the limit: you, or the customer (from the portal, or you on their behalf).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SpendLimitSetBy {
    Tenant,
    Customer,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SpendLimitSetBy {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tenant => "tenant",
            Self::Customer => "customer",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SpendLimitSetBy {
    fn from(value: &str) -> Self {
        match value {
            "tenant" => Self::Tenant,
            "customer" => Self::Customer,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SpendLimitSetBy {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SpendLimitSetBy {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SpendLimitSetBy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SpendLimitSetBy {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SpendLimitSetBy {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SpendLimitSetBy {
    fn encode(&self) -> String {
        self.to_string()
    }
}
