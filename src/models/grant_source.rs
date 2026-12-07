// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where the credit came from. `purchase` covers top-ups and paid credit packs; `adjustment` is
/// returned by a negative or voided invoice; `migrated` is the balance from before credit
/// grants; `overpayment` is money collected above an invoice's amount.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum GrantSource {
    Manual,
    Purchase,
    Plan,
    CreditNote,
    Adjustment,
    Migrated,
    Rollover,
    Coupon,
    Overpayment,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl GrantSource {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Manual => "manual",
            Self::Purchase => "purchase",
            Self::Plan => "plan",
            Self::CreditNote => "credit_note",
            Self::Adjustment => "adjustment",
            Self::Migrated => "migrated",
            Self::Rollover => "rollover",
            Self::Coupon => "coupon",
            Self::Overpayment => "overpayment",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for GrantSource {
    fn from(value: &str) -> Self {
        match value {
            "manual" => Self::Manual,
            "purchase" => Self::Purchase,
            "plan" => Self::Plan,
            "credit_note" => Self::CreditNote,
            "adjustment" => Self::Adjustment,
            "migrated" => Self::Migrated,
            "rollover" => Self::Rollover,
            "coupon" => Self::Coupon,
            "overpayment" => Self::Overpayment,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for GrantSource {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for GrantSource {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for GrantSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for GrantSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for GrantSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for GrantSource {
    fn encode(&self) -> String {
        self.to_string()
    }
}
