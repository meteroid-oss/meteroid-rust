// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where the request was made.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FeatureRequestSource {
    Dashboard,
    Api,
    Client,
    Portal,
    License,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl FeatureRequestSource {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Dashboard => "dashboard",
            Self::Api => "api",
            Self::Client => "client",
            Self::Portal => "portal",
            Self::License => "license",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for FeatureRequestSource {
    fn from(value: &str) -> Self {
        match value {
            "dashboard" => Self::Dashboard,
            "api" => Self::Api,
            "client" => Self::Client,
            "portal" => Self::Portal,
            "license" => Self::License,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for FeatureRequestSource {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for FeatureRequestSource {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for FeatureRequestSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for FeatureRequestSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for FeatureRequestSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for FeatureRequestSource {
    fn encode(&self) -> String {
        self.to_string()
    }
}
