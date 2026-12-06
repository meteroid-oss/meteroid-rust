// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why an invoice was issued: `recurring`, a period of a subscription; `one_off`, by hand or
/// for a purchase; `adjustment`, what a subscription change billed at once (prorated seats, a
/// plan or level change…); `usage_threshold`, usage billed early, past its threshold; `final`,
/// what a subscription ended at once consumed after its period's own invoice.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum InvoiceType {
    Recurring,
    OneOff,
    Adjustment,
    UsageThreshold,
    Final,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl InvoiceType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Recurring => "recurring",
            Self::OneOff => "one_off",
            Self::Adjustment => "adjustment",
            Self::UsageThreshold => "usage_threshold",
            Self::Final => "final",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for InvoiceType {
    fn from(value: &str) -> Self {
        match value {
            "recurring" => Self::Recurring,
            "one_off" => Self::OneOff,
            "adjustment" => Self::Adjustment,
            "usage_threshold" => Self::UsageThreshold,
            "final" => Self::Final,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for InvoiceType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for InvoiceType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for InvoiceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for InvoiceType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for InvoiceType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for InvoiceType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
