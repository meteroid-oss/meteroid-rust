// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What the next invoice settles besides renewing the period: `ends`, the subscription's final
/// invoice (cancelled, or reaching its end date); `plan_change`, a scheduled plan change takes
/// effect on its date; `amendment`, a scheduled amendment does.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum UpcomingInvoiceChange {
    Ends,
    PlanChange,
    Amendment,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl UpcomingInvoiceChange {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ends => "ends",
            Self::PlanChange => "plan_change",
            Self::Amendment => "amendment",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for UpcomingInvoiceChange {
    fn from(value: &str) -> Self {
        match value {
            "ends" => Self::Ends,
            "plan_change" => Self::PlanChange,
            "amendment" => Self::Amendment,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for UpcomingInvoiceChange {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for UpcomingInvoiceChange {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for UpcomingInvoiceChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for UpcomingInvoiceChange {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for UpcomingInvoiceChange {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for UpcomingInvoiceChange {
    fn encode(&self) -> String {
        self.to_string()
    }
}
