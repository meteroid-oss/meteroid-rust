// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    request_add_on::RequestAddOn, request_feature::RequestFeature, request_plan::RequestPlan,
    request_product::RequestProduct,
};
use crate::models::codec;

/// What to ask for: a feature, a plan, an add-on or a product.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CreateFeatureRequestItem {
    Feature(RequestFeature),
    Plan(RequestPlan),
    AddOn(RequestAddOn),
    Product(RequestProduct),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl CreateFeatureRequestItem {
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

impl From<RequestFeature> for CreateFeatureRequestItem {
    fn from(value: RequestFeature) -> Self {
        Self::Feature(value)
    }
}

impl From<RequestPlan> for CreateFeatureRequestItem {
    fn from(value: RequestPlan) -> Self {
        Self::Plan(value)
    }
}

impl From<RequestAddOn> for CreateFeatureRequestItem {
    fn from(value: RequestAddOn) -> Self {
        Self::AddOn(value)
    }
}

impl From<RequestProduct> for CreateFeatureRequestItem {
    fn from(value: RequestProduct) -> Self {
        Self::Product(value)
    }
}

impl Serialize for CreateFeatureRequestItem {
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

impl<'de> Deserialize<'de> for CreateFeatureRequestItem {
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
