// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a contract bills once: `termination_fee` ending its term early, `milestone` a milestone
/// of its payment schedule.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ContractChargeType {
    TerminationFee,
    Milestone,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl ContractChargeType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::TerminationFee => "termination_fee",
            Self::Milestone => "milestone",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for ContractChargeType {
    fn from(value: &str) -> Self {
        match value {
            "termination_fee" => Self::TerminationFee,
            "milestone" => Self::Milestone,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ContractChargeType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for ContractChargeType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for ContractChargeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ContractChargeType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ContractChargeType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for ContractChargeType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
