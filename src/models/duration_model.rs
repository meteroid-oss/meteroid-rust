// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    days_duration::DaysDuration, forever_duration::ForeverDuration,
    invoices_duration::InvoicesDuration, months_duration::MonthsDuration,
    until_billing_starts_duration::UntilBillingStartsDuration,
};
use crate::models::codec;

/// How long something lasts from where it counts: `forever`, `days`, `months`,
/// `until_billing_starts`, or the first `invoices` (coupons made before durations in months).
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DurationModel {
    Forever(ForeverDuration),
    Days(DaysDuration),
    Months(MonthsDuration),
    UntilBillingStarts(UntilBillingStartsDuration),
    Invoices(InvoicesDuration),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl DurationModel {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Forever(_) => Some("forever"),
            Self::Days(_) => Some("days"),
            Self::Months(_) => Some("months"),
            Self::UntilBillingStarts(_) => Some("until_billing_starts"),
            Self::Invoices(_) => Some("invoices"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<ForeverDuration> for DurationModel {
    fn from(value: ForeverDuration) -> Self {
        Self::Forever(value)
    }
}

impl From<DaysDuration> for DurationModel {
    fn from(value: DaysDuration) -> Self {
        Self::Days(value)
    }
}

impl From<MonthsDuration> for DurationModel {
    fn from(value: MonthsDuration) -> Self {
        Self::Months(value)
    }
}

impl From<UntilBillingStartsDuration> for DurationModel {
    fn from(value: UntilBillingStartsDuration) -> Self {
        Self::UntilBillingStarts(value)
    }
}

impl From<InvoicesDuration> for DurationModel {
    fn from(value: InvoicesDuration) -> Self {
        Self::Invoices(value)
    }
}

impl Serialize for DurationModel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Forever(value) => codec::internally_tagged(serializer, "type", "forever", value),
            Self::Days(value) => codec::internally_tagged(serializer, "type", "days", value),
            Self::Months(value) => codec::internally_tagged(serializer, "type", "months", value),
            Self::UntilBillingStarts(value) => {
                codec::internally_tagged(serializer, "type", "until_billing_starts", value)
            }
            Self::Invoices(value) => {
                codec::internally_tagged(serializer, "type", "invoices", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for DurationModel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "forever" => Self::Forever(codec::from_value(value)?),
            "days" => Self::Days(codec::from_value(value)?),
            "months" => Self::Months(codec::from_value(value)?),
            "until_billing_starts" => Self::UntilBillingStarts(codec::from_value(value)?),
            "invoices" => Self::Invoices(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
