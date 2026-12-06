// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutKind {
    VersionMove,
    PlanMove,
    Indexation,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::VersionMove => "version_move",
            Self::PlanMove => "plan_move",
            Self::Indexation => "indexation",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutKind {
    fn from(value: &str) -> Self {
        match value {
            "version_move" => Self::VersionMove,
            "plan_move" => Self::PlanMove,
            "indexation" => Self::Indexation,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
