// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What a property's value is: `text`, `number`, `boolean`, `date` (`YYYY-MM-DD`), `datetime`
/// (RFC 3339), `single_select` (one of `config.options`), `multi_select` (some of them), `json`
/// (any JSON value), `url` or `email`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CustomPropertyType {
    Text,
    Number,
    Boolean,
    Date,
    Datetime,
    SingleSelect,
    MultiSelect,
    Json,
    Url,
    Email,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl CustomPropertyType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Text => "text",
            Self::Number => "number",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Datetime => "datetime",
            Self::SingleSelect => "single_select",
            Self::MultiSelect => "multi_select",
            Self::Json => "json",
            Self::Url => "url",
            Self::Email => "email",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for CustomPropertyType {
    fn from(value: &str) -> Self {
        match value {
            "text" => Self::Text,
            "number" => Self::Number,
            "boolean" => Self::Boolean,
            "date" => Self::Date,
            "datetime" => Self::Datetime,
            "single_select" => Self::SingleSelect,
            "multi_select" => Self::MultiSelect,
            "json" => Self::Json,
            "url" => Self::Url,
            "email" => Self::Email,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CustomPropertyType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for CustomPropertyType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for CustomPropertyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for CustomPropertyType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for CustomPropertyType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for CustomPropertyType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
