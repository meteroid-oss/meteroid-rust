// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    boolean_feature::BooleanFeature, limit_feature::LimitFeature, value_feature::ValueFeature,
};
use crate::models::codec;

/// What a feature is. Its type, `value_type`, `counted_by`, `metric` and `credit_unit` are fixed
/// once created.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FeatureType {
    Boolean(BooleanFeature),
    Value(ValueFeature),
    Limit(Box<LimitFeature>),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl FeatureType {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Boolean(_) => Some("boolean"),
            Self::Value(_) => Some("value"),
            Self::Limit(_) => Some("limit"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<BooleanFeature> for FeatureType {
    fn from(value: BooleanFeature) -> Self {
        Self::Boolean(value)
    }
}

impl From<ValueFeature> for FeatureType {
    fn from(value: ValueFeature) -> Self {
        Self::Value(value)
    }
}

impl From<LimitFeature> for FeatureType {
    fn from(value: LimitFeature) -> Self {
        Self::Limit(Box::new(value))
    }
}

impl Serialize for FeatureType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Boolean(value) => codec::internally_tagged(serializer, "type", "boolean", value),
            Self::Value(value) => codec::internally_tagged(serializer, "type", "value", value),
            Self::Limit(value) => codec::internally_tagged(serializer, "type", "limit", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for FeatureType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "boolean" => Self::Boolean(codec::from_value(value)?),
            "value" => Self::Value(codec::from_value(value)?),
            "limit" => Self::Limit(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
