// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum EntitlementTier {
    Default,
    Plan,
    PlanVersion,
    Subscription,
    AddOn,
    Customer,
    ResourceOverride,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl EntitlementTier {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Default => "DEFAULT",
            Self::Plan => "PLAN",
            Self::PlanVersion => "PLAN_VERSION",
            Self::Subscription => "SUBSCRIPTION",
            Self::AddOn => "ADD_ON",
            Self::Customer => "CUSTOMER",
            Self::ResourceOverride => "RESOURCE_OVERRIDE",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for EntitlementTier {
    fn from(value: &str) -> Self {
        match value {
            "DEFAULT" => Self::Default,
            "PLAN" => Self::Plan,
            "PLAN_VERSION" => Self::PlanVersion,
            "SUBSCRIPTION" => Self::Subscription,
            "ADD_ON" => Self::AddOn,
            "CUSTOMER" => Self::Customer,
            "RESOURCE_OVERRIDE" => Self::ResourceOverride,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for EntitlementTier {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for EntitlementTier {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for EntitlementTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for EntitlementTier {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EntitlementTier {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for EntitlementTier {
    fn encode(&self) -> String {
        self.to_string()
    }
}
