// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    days_duration::DaysDuration, forever_duration::ForeverDuration,
    months_duration::MonthsDuration, until_billing_starts_duration::UntilBillingStartsDuration,
};
use crate::models::codec;

/// How long something lasts, as written: `forever`, `days`, `months` or `until_billing_starts`.
/// Each use takes some of them.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DurationInput {
    Forever(ForeverDuration),
    Days(DaysDuration),
    Months(MonthsDuration),
    UntilBillingStarts(UntilBillingStartsDuration),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl DurationInput {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Forever(_) => Some("forever"),
            Self::Days(_) => Some("days"),
            Self::Months(_) => Some("months"),
            Self::UntilBillingStarts(_) => Some("until_billing_starts"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<ForeverDuration> for DurationInput {
    fn from(value: ForeverDuration) -> Self {
        Self::Forever(value)
    }
}

impl From<DaysDuration> for DurationInput {
    fn from(value: DaysDuration) -> Self {
        Self::Days(value)
    }
}

impl From<MonthsDuration> for DurationInput {
    fn from(value: MonthsDuration) -> Self {
        Self::Months(value)
    }
}

impl From<UntilBillingStartsDuration> for DurationInput {
    fn from(value: UntilBillingStartsDuration) -> Self {
        Self::UntilBillingStarts(value)
    }
}

impl Serialize for DurationInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Forever(value) => codec::internally_tagged(serializer, "type", "forever", value),
            Self::Days(value) => codec::internally_tagged(serializer, "type", "days", value),
            Self::Months(value) => codec::internally_tagged(serializer, "type", "months", value),
            Self::UntilBillingStarts(value) => {
                codec::internally_tagged(serializer, "type", "until_billing_starts", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for DurationInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "forever" => Self::Forever(codec::from_value(value)?),
            "days" => Self::Days(codec::from_value(value)?),
            "months" => Self::Months(codec::from_value(value)?),
            "until_billing_starts" => Self::UntilBillingStarts(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
