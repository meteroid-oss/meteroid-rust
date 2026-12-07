// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Where a change made stands: `applied` in force; `scheduled` waiting for `effective_date` (see
/// the subscription's `schedule`); `pending_payment` waiting for the payment of
/// `awaiting_payment`, the invoice billing it, and applied once that invoice is paid;
/// `checkout_required` not made yet, made once the customer pays `checkout`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ChangeStatus {
    Applied,
    Scheduled,
    PendingPayment,
    CheckoutRequired,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl ChangeStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Applied => "applied",
            Self::Scheduled => "scheduled",
            Self::PendingPayment => "pending_payment",
            Self::CheckoutRequired => "checkout_required",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for ChangeStatus {
    fn from(value: &str) -> Self {
        match value {
            "applied" => Self::Applied,
            "scheduled" => Self::Scheduled,
            "pending_payment" => Self::PendingPayment,
            "checkout_required" => Self::CheckoutRequired,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ChangeStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for ChangeStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for ChangeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ChangeStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ChangeStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for ChangeStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
