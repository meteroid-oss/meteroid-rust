// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a period's events are aggregated into its usage: `count` counts them; `sum`, `mean`,
/// `min` and `max` read the numeric `aggregation_key` property; `latest` takes the value of the
/// last event; `count_distinct` counts the distinct values of `aggregation_key`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Aggregation {
    Count,
    Latest,
    Max,
    Min,
    Mean,
    Sum,
    CountDistinct,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl Aggregation {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Count => "count",
            Self::Latest => "latest",
            Self::Max => "max",
            Self::Min => "min",
            Self::Mean => "mean",
            Self::Sum => "sum",
            Self::CountDistinct => "count_distinct",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for Aggregation {
    fn from(value: &str) -> Self {
        match value {
            "count" => Self::Count,
            "latest" => Self::Latest,
            "max" => Self::Max,
            "min" => Self::Min,
            "mean" => Self::Mean,
            "sum" => Self::Sum,
            "count_distinct" => Self::CountDistinct,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for Aggregation {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for Aggregation {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for Aggregation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Aggregation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for Aggregation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for Aggregation {
    fn encode(&self) -> String {
        self.to_string()
    }
}
