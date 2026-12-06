// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// When the seats an increase adds are in force: `immediate` at once, their prorated invoice
/// issued beside them as the subscription's invoicing says; `on_payment` once the invoice billing
/// them is paid, the change `pending_payment` until then (an increase billing nothing applies at
/// once).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum SeatActivation {
    Immediate,
    OnPayment,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl SeatActivation {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Immediate => "immediate",
            Self::OnPayment => "on_payment",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for SeatActivation {
    fn from(value: &str) -> Self {
        match value {
            "immediate" => Self::Immediate,
            "on_payment" => Self::OnPayment,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for SeatActivation {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for SeatActivation {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for SeatActivation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for SeatActivation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SeatActivation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for SeatActivation {
    fn encode(&self) -> String {
        self.to_string()
    }
}
