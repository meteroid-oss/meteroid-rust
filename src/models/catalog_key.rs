// this file is @generated
use super::catalog_ref_input::CatalogRefInput;

/// A catalog object named in a write: by its id or its code, or as a response names it
/// (`{"id": …, "code": …}`, read by its id).
///
/// One of string or [`CatalogRefInput`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum CatalogKey {
    String(String),
    CatalogRefInput(Box<CatalogRefInput>),
    /// A value of another JSON type, as received.
    Unknown(serde_json::Value),
}

impl CatalogKey {
    /// The value, if it is a string.
    #[must_use]
    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value.as_str()),
            _ => None,
        }
    }

    /// The value, if it is a [`CatalogRefInput`].
    #[must_use]
    pub fn as_catalog_ref_input(&self) -> Option<&CatalogRefInput> {
        match self {
            Self::CatalogRefInput(value) => Some(&**value),
            _ => None,
        }
    }
}

impl From<String> for CatalogKey {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for CatalogKey {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<CatalogRefInput> for CatalogKey {
    fn from(value: CatalogRefInput) -> Self {
        Self::CatalogRefInput(value.into())
    }
}

impl serde::Serialize for CatalogKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::String(value) => serde::Serialize::serialize(value, serializer),
            Self::CatalogRefInput(value) => serde::Serialize::serialize(value, serializer),
            Self::Unknown(value) => serde::Serialize::serialize(value, serializer),
        }
    }
}

impl<'de> serde::Deserialize<'de> for CatalogKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Ok(match crate::models::codec::json_type(&value) {
            "string" | "empty" => Self::String(crate::models::codec::from_value(value)?),
            "object" => Self::CatalogRefInput(crate::models::codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
