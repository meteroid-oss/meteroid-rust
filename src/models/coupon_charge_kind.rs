// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a charge bills for, as the plan editor names it: a fixed fee (every period or once),
/// seats, usage (its levels and included amounts too), or a credit pack.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CouponChargeKind {
    Fixed,
    Seats,
    Usage,
    Credit,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CouponChargeKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Fixed => "fixed",
            Self::Seats => "seats",
            Self::Usage => "usage",
            Self::Credit => "credit",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CouponChargeKind {
    fn from(value: &str) -> Self {
        match value {
            "fixed" => Self::Fixed,
            "seats" => Self::Seats,
            "usage" => Self::Usage,
            "credit" => Self::Credit,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CouponChargeKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CouponChargeKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CouponChargeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CouponChargeKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CouponChargeKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CouponChargeKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
