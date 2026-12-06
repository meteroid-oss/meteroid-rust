// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a code is refused: `not_found` no live coupon has it; `ambiguous` several match it, none
/// exactly; `not_redeemable` not now (see `reason`); `already_redeemed` the customer already
/// redeemed it, or had its offer; `already_applied` its offer is already the subscription's;
/// `not_eligible` the customer is outside its eligibility; `not_applicable` not for this
/// purchase (see `reason`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CouponRefusalCode {
    NotFound,
    Ambiguous,
    NotRedeemable,
    AlreadyRedeemed,
    AlreadyApplied,
    NotEligible,
    NotApplicable,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CouponRefusalCode {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::NotFound => "not_found",
            Self::Ambiguous => "ambiguous",
            Self::NotRedeemable => "not_redeemable",
            Self::AlreadyRedeemed => "already_redeemed",
            Self::AlreadyApplied => "already_applied",
            Self::NotEligible => "not_eligible",
            Self::NotApplicable => "not_applicable",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CouponRefusalCode {
    fn from(value: &str) -> Self {
        match value {
            "not_found" => Self::NotFound,
            "ambiguous" => Self::Ambiguous,
            "not_redeemable" => Self::NotRedeemable,
            "already_redeemed" => Self::AlreadyRedeemed,
            "already_applied" => Self::AlreadyApplied,
            "not_eligible" => Self::NotEligible,
            "not_applicable" => Self::NotApplicable,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CouponRefusalCode {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CouponRefusalCode {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CouponRefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CouponRefusalCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CouponRefusalCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CouponRefusalCode {
    fn encode(&self) -> String {
        self.to_string()
    }
}
