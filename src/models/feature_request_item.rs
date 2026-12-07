// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    requested_add_on::RequestedAddOn, requested_feature::RequestedFeature,
    requested_plan::RequestedPlan, requested_product::RequestedProduct,
};
use crate::models::codec;

/// What a request asks for: a feature, a plan, an add-on or a product.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FeatureRequestItem {
    Feature(RequestedFeature),
    Plan(RequestedPlan),
    AddOn(RequestedAddOn),
    Product(RequestedProduct),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl FeatureRequestItem {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Feature(_) => Some("feature"),
            Self::Plan(_) => Some("plan"),
            Self::AddOn(_) => Some("add_on"),
            Self::Product(_) => Some("product"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<RequestedFeature> for FeatureRequestItem {
    fn from(value: RequestedFeature) -> Self {
        Self::Feature(value)
    }
}

impl From<RequestedPlan> for FeatureRequestItem {
    fn from(value: RequestedPlan) -> Self {
        Self::Plan(value)
    }
}

impl From<RequestedAddOn> for FeatureRequestItem {
    fn from(value: RequestedAddOn) -> Self {
        Self::AddOn(value)
    }
}

impl From<RequestedProduct> for FeatureRequestItem {
    fn from(value: RequestedProduct) -> Self {
        Self::Product(value)
    }
}

impl Serialize for FeatureRequestItem {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Feature(value) => codec::internally_tagged(serializer, "type", "feature", value),
            Self::Plan(value) => codec::internally_tagged(serializer, "type", "plan", value),
            Self::AddOn(value) => codec::internally_tagged(serializer, "type", "add_on", value),
            Self::Product(value) => codec::internally_tagged(serializer, "type", "product", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for FeatureRequestItem {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "feature" => Self::Feature(codec::from_value(value)?),
            "plan" => Self::Plan(codec::from_value(value)?),
            "add_on" => Self::AddOn(codec::from_value(value)?),
            "product" => Self::Product(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
