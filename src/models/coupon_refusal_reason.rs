// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a `not_redeemable` or `not_applicable` refusal is about: `not_yet_valid`, `expired`,
/// `archived` (the coupon or its offer), `disabled`, `limit_reached`; `plan`, `add_ons`,
/// `currency` (credit in another), `no_amount_in` (a fixed amount missing in the currency),
/// `trial` (an offer with a trial on a running subscription), `ends_before` (the subscription
/// ends before its discounts would start).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CouponRefusalReason {
    NotYetValid,
    Expired,
    Archived,
    Disabled,
    LimitReached,
    Plan,
    AddOns,
    Currency,
    NoAmountIn,
    Trial,
    EndsBefore,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CouponRefusalReason {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::NotYetValid => "not_yet_valid",
            Self::Expired => "expired",
            Self::Archived => "archived",
            Self::Disabled => "disabled",
            Self::LimitReached => "limit_reached",
            Self::Plan => "plan",
            Self::AddOns => "add_ons",
            Self::Currency => "currency",
            Self::NoAmountIn => "no_amount_in",
            Self::Trial => "trial",
            Self::EndsBefore => "ends_before",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CouponRefusalReason {
    fn from(value: &str) -> Self {
        match value {
            "not_yet_valid" => Self::NotYetValid,
            "expired" => Self::Expired,
            "archived" => Self::Archived,
            "disabled" => Self::Disabled,
            "limit_reached" => Self::LimitReached,
            "plan" => Self::Plan,
            "add_ons" => Self::AddOns,
            "currency" => Self::Currency,
            "no_amount_in" => Self::NoAmountIn,
            "trial" => Self::Trial,
            "ends_before" => Self::EndsBefore,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CouponRefusalReason {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CouponRefusalReason {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CouponRefusalReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CouponRefusalReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CouponRefusalReason {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CouponRefusalReason {
    fn encode(&self) -> String {
        self.to_string()
    }
}
