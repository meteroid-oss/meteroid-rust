// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a row belongs to, which gives the order rows apply in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OwnerType {
    Feature,
    FeatureEveryone,
    Plan,
    PlanVersion,
    AddOn,
    Subscription,
    Quote,
    Customer,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl OwnerType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Feature => "feature",
            Self::FeatureEveryone => "feature_everyone",
            Self::Plan => "plan",
            Self::PlanVersion => "plan_version",
            Self::AddOn => "add_on",
            Self::Subscription => "subscription",
            Self::Quote => "quote",
            Self::Customer => "customer",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for OwnerType {
    fn from(value: &str) -> Self {
        match value {
            "feature" => Self::Feature,
            "feature_everyone" => Self::FeatureEveryone,
            "plan" => Self::Plan,
            "plan_version" => Self::PlanVersion,
            "add_on" => Self::AddOn,
            "subscription" => Self::Subscription,
            "quote" => Self::Quote,
            "customer" => Self::Customer,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for OwnerType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for OwnerType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for OwnerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for OwnerType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for OwnerType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for OwnerType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
