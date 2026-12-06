// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a row sits in the order rows apply in, first to last: the feature's defaults for
/// everyone, its defaults where held, the plan, the plan version, the subscription, its add-ons,
/// the customer's override, and an override for one resource.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum EntitlementTier {
    DefaultForEveryone,
    Default,
    Plan,
    PlanVersion,
    Subscription,
    AddOn,
    CustomerOverride,
    OverrideForResource,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl EntitlementTier {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::DefaultForEveryone => "default_for_everyone",
            Self::Default => "default",
            Self::Plan => "plan",
            Self::PlanVersion => "plan_version",
            Self::Subscription => "subscription",
            Self::AddOn => "add_on",
            Self::CustomerOverride => "customer_override",
            Self::OverrideForResource => "override_for_resource",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for EntitlementTier {
    fn from(value: &str) -> Self {
        match value {
            "default_for_everyone" => Self::DefaultForEveryone,
            "default" => Self::Default,
            "plan" => Self::Plan,
            "plan_version" => Self::PlanVersion,
            "subscription" => Self::Subscription,
            "add_on" => Self::AddOn,
            "customer_override" => Self::CustomerOverride,
            "override_for_resource" => Self::OverrideForResource,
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
