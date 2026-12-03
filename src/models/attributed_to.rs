// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    attributed_to_customer_variant::AttributedToCustomerVariant,
    attributed_to_type_variant::AttributedToTypeVariant,
};
use crate::models::codec;

/// `customer`: the customer's own subscriptions bill every event. `type`: the subscriptions of the
/// resource whose key the event carries (`property`, else the type's keys, canonical first) bill
/// it; events naming no subscribed resource go to the customer's own subscriptions.
///
/// Variants are told apart by `kind`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AttributedTo {
    Customer(AttributedToCustomerVariant),
    Type(AttributedToTypeVariant),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl AttributedTo {
    /// The `kind` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Customer(_) => Some("customer"),
            Self::Type(_) => Some("type"),
            Self::Unknown(value) => value.get("kind")?.as_str(),
        }
    }
}

impl From<AttributedToCustomerVariant> for AttributedTo {
    fn from(value: AttributedToCustomerVariant) -> Self {
        Self::Customer(value)
    }
}

impl From<AttributedToTypeVariant> for AttributedTo {
    fn from(value: AttributedToTypeVariant) -> Self {
        Self::Type(value)
    }
}

impl Serialize for AttributedTo {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Customer(value) => {
                codec::internally_tagged(serializer, "kind", "customer", value)
            }
            Self::Type(value) => codec::internally_tagged(serializer, "kind", "type", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for AttributedTo {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "kind")?;
        Ok(match tag.as_str() {
            "customer" => Self::Customer(codec::from_value(value)?),
            "type" => Self::Type(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
