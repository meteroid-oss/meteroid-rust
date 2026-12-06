// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The tenant's environment: `production` bills for real; the others are for tests.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TenantEnvironment {
    Production,
    Staging,
    Qa,
    Development,
    Sandbox,
    Demo,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TenantEnvironment {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Production => "production",
            Self::Staging => "staging",
            Self::Qa => "qa",
            Self::Development => "development",
            Self::Sandbox => "sandbox",
            Self::Demo => "demo",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TenantEnvironment {
    fn from(value: &str) -> Self {
        match value {
            "production" => Self::Production,
            "staging" => Self::Staging,
            "qa" => Self::Qa,
            "development" => Self::Development,
            "sandbox" => Self::Sandbox,
            "demo" => Self::Demo,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TenantEnvironment {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TenantEnvironment {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TenantEnvironment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TenantEnvironment {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TenantEnvironment {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TenantEnvironment {
    fn encode(&self) -> String {
        self.to_string()
    }
}
