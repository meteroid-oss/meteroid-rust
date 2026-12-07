// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    cancellable_anytime::CancellableAnytime, cancellable_at_term_end::CancellableAtTermEnd,
    cancellable_with_fee::CancellableWithFee,
};
use crate::models::codec;

/// When the subscription may be cancelled before its term ends: `anytime`; `at_term_end` only
/// (a lock-in); `with_fee`, earlier with an early-termination fee. A lock-in or a fee is
/// Enterprise's full contract terms.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TermCancellation {
    Anytime(CancellableAnytime),
    AtTermEnd(CancellableAtTermEnd),
    WithFee(CancellableWithFee),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl TermCancellation {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Anytime(_) => Some("anytime"),
            Self::AtTermEnd(_) => Some("at_term_end"),
            Self::WithFee(_) => Some("with_fee"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<CancellableAnytime> for TermCancellation {
    fn from(value: CancellableAnytime) -> Self {
        Self::Anytime(value)
    }
}

impl From<CancellableAtTermEnd> for TermCancellation {
    fn from(value: CancellableAtTermEnd) -> Self {
        Self::AtTermEnd(value)
    }
}

impl From<CancellableWithFee> for TermCancellation {
    fn from(value: CancellableWithFee) -> Self {
        Self::WithFee(value)
    }
}

impl Serialize for TermCancellation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Anytime(value) => codec::internally_tagged(serializer, "type", "anytime", value),
            Self::AtTermEnd(value) => {
                codec::internally_tagged(serializer, "type", "at_term_end", value)
            }
            Self::WithFee(value) => codec::internally_tagged(serializer, "type", "with_fee", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for TermCancellation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "anytime" => Self::Anytime(codec::from_value(value)?),
            "at_term_end" => Self::AtTermEnd(codec::from_value(value)?),
            "with_fee" => Self::WithFee(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
