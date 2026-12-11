// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a metric's usage is: a quantity, or an amount of money in the subscription's currency.
/// The portal and pricing pages show money as amounts; a percentage or a price from events bills
/// the sum as an amount either way.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum MetricMeasure {
    Quantity,
    Money,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl MetricMeasure {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Quantity => "quantity",
            Self::Money => "money",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for MetricMeasure {
    fn from(value: &str) -> Self {
        match value {
            "quantity" => Self::Quantity,
            "money" => Self::Money,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for MetricMeasure {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for MetricMeasure {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for MetricMeasure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for MetricMeasure {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for MetricMeasure {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for MetricMeasure {
    fn encode(&self) -> String {
        self.to_string()
    }
}
