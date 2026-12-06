// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// The group a grant is shown in: `included` (credit a plan includes, renewed with it),
/// `prepaid` (credit bought), `bonus` (credit given) or `account_balance` (the customer's money
/// that pays any invoice: credit notes, returned invoices, the balance from before grants).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum GrantKind {
    Included,
    Prepaid,
    Bonus,
    AccountBalance,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl GrantKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Included => "included",
            Self::Prepaid => "prepaid",
            Self::Bonus => "bonus",
            Self::AccountBalance => "account_balance",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for GrantKind {
    fn from(value: &str) -> Self {
        match value {
            "included" => Self::Included,
            "prepaid" => Self::Prepaid,
            "bonus" => Self::Bonus,
            "account_balance" => Self::AccountBalance,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for GrantKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for GrantKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for GrantKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for GrantKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for GrantKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for GrantKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
