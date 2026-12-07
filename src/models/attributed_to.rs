// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    customer_attribution::CustomerAttribution, resource_type_attribution::ResourceTypeAttribution,
};
use crate::models::codec;

/// Whose subscriptions bill the metric's events. `customer`: the customer's own. `resource_type`:
/// the subscriptions of the resource whose key the event carries (`property`, else the type's
/// keys, canonical first); an event naming no subscribed resource goes to the customer's own.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AttributedTo {
    Customer(CustomerAttribution),
    ResourceType(ResourceTypeAttribution),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl AttributedTo {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Customer(_) => Some("customer"),
            Self::ResourceType(_) => Some("resource_type"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<CustomerAttribution> for AttributedTo {
    fn from(value: CustomerAttribution) -> Self {
        Self::Customer(value)
    }
}

impl From<ResourceTypeAttribution> for AttributedTo {
    fn from(value: ResourceTypeAttribution) -> Self {
        Self::ResourceType(value)
    }
}

impl Serialize for AttributedTo {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Customer(value) => {
                codec::internally_tagged(serializer, "type", "customer", value)
            }
            Self::ResourceType(value) => {
                codec::internally_tagged(serializer, "type", "resource_type", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for AttributedTo {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "customer" => Self::Customer(codec::from_value(value)?),
            "resource_type" => Self::ResourceType(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
