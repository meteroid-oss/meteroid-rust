// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    billing_cycle_reset::BillingCycleReset, calendar_reset::CalendarReset,
    fixed_window_reset::FixedWindowReset, never_reset::NeverReset,
    sliding_window_reset::SlidingWindowReset,
};
use crate::models::codec;

/// When the usage counted against a limit starts again from zero.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Reset {
    BillingCycle(BillingCycleReset),
    Never(NeverReset),
    Calendar(CalendarReset),
    FixedWindow(FixedWindowReset),
    SlidingWindow(SlidingWindowReset),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl Reset {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::BillingCycle(_) => Some("billing_cycle"),
            Self::Never(_) => Some("never"),
            Self::Calendar(_) => Some("calendar"),
            Self::FixedWindow(_) => Some("fixed_window"),
            Self::SlidingWindow(_) => Some("sliding_window"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<BillingCycleReset> for Reset {
    fn from(value: BillingCycleReset) -> Self {
        Self::BillingCycle(value)
    }
}

impl From<NeverReset> for Reset {
    fn from(value: NeverReset) -> Self {
        Self::Never(value)
    }
}

impl From<CalendarReset> for Reset {
    fn from(value: CalendarReset) -> Self {
        Self::Calendar(value)
    }
}

impl From<FixedWindowReset> for Reset {
    fn from(value: FixedWindowReset) -> Self {
        Self::FixedWindow(value)
    }
}

impl From<SlidingWindowReset> for Reset {
    fn from(value: SlidingWindowReset) -> Self {
        Self::SlidingWindow(value)
    }
}

impl Serialize for Reset {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::BillingCycle(value) => {
                codec::internally_tagged(serializer, "type", "billing_cycle", value)
            }
            Self::Never(value) => codec::internally_tagged(serializer, "type", "never", value),
            Self::Calendar(value) => {
                codec::internally_tagged(serializer, "type", "calendar", value)
            }
            Self::FixedWindow(value) => {
                codec::internally_tagged(serializer, "type", "fixed_window", value)
            }
            Self::SlidingWindow(value) => {
                codec::internally_tagged(serializer, "type", "sliding_window", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Reset {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "billing_cycle" => Self::BillingCycle(codec::from_value(value)?),
            "never" => Self::Never(codec::from_value(value)?),
            "calendar" => Self::Calendar(codec::from_value(value)?),
            "fixed_window" => Self::FixedWindow(codec::from_value(value)?),
            "sliding_window" => Self::SlidingWindow(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
