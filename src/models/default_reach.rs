// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Who a feature's default row reaches: `held`, the customers holding the feature's product
/// (every customer for a feature without one); `everyone`, every customer, product held or not.
/// Where both reach a customer, the default where held wins.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum DefaultReach {
    Held,
    Everyone,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl DefaultReach {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Held => "held",
            Self::Everyone => "everyone",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for DefaultReach {
    fn from(value: &str) -> Self {
        match value {
            "held" => Self::Held,
            "everyone" => Self::Everyone,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for DefaultReach {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for DefaultReach {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for DefaultReach {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for DefaultReach {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for DefaultReach {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for DefaultReach {
    fn encode(&self) -> String {
        self.to_string()
    }
}
