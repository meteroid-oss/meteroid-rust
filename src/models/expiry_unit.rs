// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What an expiry counts in: `days`, `months`, or `billing_period` (at the end of the period
/// invoiced, without a `value`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ExpiryUnit {
    Days,
    Months,
    BillingPeriod,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl ExpiryUnit {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Days => "days",
            Self::Months => "months",
            Self::BillingPeriod => "billing_period",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for ExpiryUnit {
    fn from(value: &str) -> Self {
        match value {
            "days" => Self::Days,
            "months" => Self::Months,
            "billing_period" => Self::BillingPeriod,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ExpiryUnit {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for ExpiryUnit {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for ExpiryUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ExpiryUnit {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ExpiryUnit {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for ExpiryUnit {
    fn encode(&self) -> String {
        self.to_string()
    }
}
