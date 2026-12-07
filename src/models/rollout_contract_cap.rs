// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a contract's increase is capped by: `contract_uplift` (its term's own, none without
/// one) or `rollout_cap` (`cap_percent`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RolloutContractCap {
    ContractUplift,
    RolloutCap,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl RolloutContractCap {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ContractUplift => "contract_uplift",
            Self::RolloutCap => "rollout_cap",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for RolloutContractCap {
    fn from(value: &str) -> Self {
        match value {
            "contract_uplift" => Self::ContractUplift,
            "rollout_cap" => Self::RolloutCap,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for RolloutContractCap {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for RolloutContractCap {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for RolloutContractCap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RolloutContractCap {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RolloutContractCap {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for RolloutContractCap {
    fn encode(&self) -> String {
        self.to_string()
    }
}
