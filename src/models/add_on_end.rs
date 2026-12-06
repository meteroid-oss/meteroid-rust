// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{add_on_kept::AddOnKept, add_on_removed::AddOnRemoved};
use crate::models::codec;

/// What an add-on given for a window does at its end: `remove`, or `keep` it paid.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum AddOnEnd {
    Remove(AddOnRemoved),
    Keep(AddOnKept),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl AddOnEnd {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Remove(_) => Some("remove"),
            Self::Keep(_) => Some("keep"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<AddOnRemoved> for AddOnEnd {
    fn from(value: AddOnRemoved) -> Self {
        Self::Remove(value)
    }
}

impl From<AddOnKept> for AddOnEnd {
    fn from(value: AddOnKept) -> Self {
        Self::Keep(value)
    }
}

impl Serialize for AddOnEnd {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Remove(value) => codec::internally_tagged(serializer, "type", "remove", value),
            Self::Keep(value) => codec::internally_tagged(serializer, "type", "keep", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for AddOnEnd {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "remove" => Self::Remove(codec::from_value(value)?),
            "keep" => Self::Keep(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
