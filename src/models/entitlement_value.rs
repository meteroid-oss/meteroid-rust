// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    json_value::JsonValue, limit_value::LimitValue, number_value::NumberValue, off_value::OffValue,
    on_value::OnValue, text_value::TextValue, unlimited_value::UnlimitedValue,
};
use crate::models::codec;

/// The value a row gives, of the feature's type. A boolean takes `on` or `off`. A limit takes
/// `limit`, `unlimited` or `off`: `off` means not entitled at all, while a limit of 0 is
/// entitled to none. A limit counted from credits takes `on` or `off`: its amount is the
/// customer's balance. A value feature takes `number`, `text` (also a select's option) or `json`.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum EntitlementValue {
    On(OnValue),
    Off(OffValue),
    Limit(LimitValue),
    Unlimited(UnlimitedValue),
    Number(NumberValue),
    Text(TextValue),
    Json(JsonValue),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl EntitlementValue {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::On(_) => Some("on"),
            Self::Off(_) => Some("off"),
            Self::Limit(_) => Some("limit"),
            Self::Unlimited(_) => Some("unlimited"),
            Self::Number(_) => Some("number"),
            Self::Text(_) => Some("text"),
            Self::Json(_) => Some("json"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<OnValue> for EntitlementValue {
    fn from(value: OnValue) -> Self {
        Self::On(value)
    }
}

impl From<OffValue> for EntitlementValue {
    fn from(value: OffValue) -> Self {
        Self::Off(value)
    }
}

impl From<LimitValue> for EntitlementValue {
    fn from(value: LimitValue) -> Self {
        Self::Limit(value)
    }
}

impl From<UnlimitedValue> for EntitlementValue {
    fn from(value: UnlimitedValue) -> Self {
        Self::Unlimited(value)
    }
}

impl From<NumberValue> for EntitlementValue {
    fn from(value: NumberValue) -> Self {
        Self::Number(value)
    }
}

impl From<TextValue> for EntitlementValue {
    fn from(value: TextValue) -> Self {
        Self::Text(value)
    }
}

impl From<JsonValue> for EntitlementValue {
    fn from(value: JsonValue) -> Self {
        Self::Json(value)
    }
}

impl Serialize for EntitlementValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::On(value) => codec::internally_tagged(serializer, "type", "on", value),
            Self::Off(value) => codec::internally_tagged(serializer, "type", "off", value),
            Self::Limit(value) => codec::internally_tagged(serializer, "type", "limit", value),
            Self::Unlimited(value) => {
                codec::internally_tagged(serializer, "type", "unlimited", value)
            }
            Self::Number(value) => codec::internally_tagged(serializer, "type", "number", value),
            Self::Text(value) => codec::internally_tagged(serializer, "type", "text", value),
            Self::Json(value) => codec::internally_tagged(serializer, "type", "json", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for EntitlementValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "on" => Self::On(codec::from_value(value)?),
            "off" => Self::Off(codec::from_value(value)?),
            "limit" => Self::Limit(codec::from_value(value)?),
            "unlimited" => Self::Unlimited(codec::from_value(value)?),
            "number" => Self::Number(codec::from_value(value)?),
            "text" => Self::Text(codec::from_value(value)?),
            "json" => Self::Json(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
