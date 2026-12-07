// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{fixed_discount::FixedDiscount, percentage_discount::PercentageDiscount};
use crate::models::codec;

/// What a discount takes off each invoice: a `percentage`, or a `fixed` amount.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DiscountValue {
    Percentage(PercentageDiscount),
    Fixed(FixedDiscount),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl DiscountValue {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Percentage(_) => Some("percentage"),
            Self::Fixed(_) => Some("fixed"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<PercentageDiscount> for DiscountValue {
    fn from(value: PercentageDiscount) -> Self {
        Self::Percentage(value)
    }
}

impl From<FixedDiscount> for DiscountValue {
    fn from(value: FixedDiscount) -> Self {
        Self::Fixed(value)
    }
}

impl Serialize for DiscountValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Percentage(value) => {
                codec::internally_tagged(serializer, "type", "percentage", value)
            }
            Self::Fixed(value) => codec::internally_tagged(serializer, "type", "fixed", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for DiscountValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "percentage" => Self::Percentage(codec::from_value(value)?),
            "fixed" => Self::Fixed(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
