// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What the checkout buys: `self_serve` a new subscription, created when it is paid
/// (`POST /checkout-sessions`); `subscription_activation` the activation of a subscription
/// waiting for its checkout; `plan_change` a plan change of a subscription, from the customer
/// portal or a plan change asking `checkout`; `add_on_purchase` an add-on bought for a
/// subscription, from the customer portal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CheckoutKind {
    SelfServe,
    SubscriptionActivation,
    PlanChange,
    AddOnPurchase,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CheckoutKind {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::SelfServe => "self_serve",
            Self::SubscriptionActivation => "subscription_activation",
            Self::PlanChange => "plan_change",
            Self::AddOnPurchase => "add_on_purchase",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CheckoutKind {
    fn from(value: &str) -> Self {
        match value {
            "self_serve" => Self::SelfServe,
            "subscription_activation" => Self::SubscriptionActivation,
            "plan_change" => Self::PlanChange,
            "add_on_purchase" => Self::AddOnPurchase,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CheckoutKind {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CheckoutKind {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CheckoutKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CheckoutKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CheckoutKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CheckoutKind {
    fn encode(&self) -> String {
        self.to_string()
    }
}
