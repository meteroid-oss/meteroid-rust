// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Who changed something: a user, the customer, an API key, an OAuth app, or Meteroid itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum EventActorType {
    User,
    Customer,
    System,
    ApiKey,
    OauthApp,
    Workflow,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl EventActorType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::User => "user",
            Self::Customer => "customer",
            Self::System => "system",
            Self::ApiKey => "api_key",
            Self::OauthApp => "oauth_app",
            Self::Workflow => "workflow",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for EventActorType {
    fn from(value: &str) -> Self {
        match value {
            "user" => Self::User,
            "customer" => Self::Customer,
            "system" => Self::System,
            "api_key" => Self::ApiKey,
            "oauth_app" => Self::OauthApp,
            "workflow" => Self::Workflow,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for EventActorType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for EventActorType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for EventActorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for EventActorType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EventActorType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for EventActorType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
