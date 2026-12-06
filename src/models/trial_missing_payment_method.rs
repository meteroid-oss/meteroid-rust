// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    await_payment::AwaitPayment, cancel_without_payment_method::CancelWithoutPaymentMethod,
    convert_without_payment_method::ConvertWithoutPaymentMethod,
    switch_without_payment_method::SwitchWithoutPaymentMethod,
};
use crate::models::codec;

/// What a converting trial's end does if the subscription is charged automatically and has no
/// payment method then: `await_payment`, `cancel`, `switch` or `convert`. A subscription paid by
/// invoice converts and is invoiced on its terms.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TrialMissingPaymentMethod {
    AwaitPayment(AwaitPayment),
    Cancel(CancelWithoutPaymentMethod),
    Switch(SwitchWithoutPaymentMethod),
    Convert(ConvertWithoutPaymentMethod),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl TrialMissingPaymentMethod {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::AwaitPayment(_) => Some("await_payment"),
            Self::Cancel(_) => Some("cancel"),
            Self::Switch(_) => Some("switch"),
            Self::Convert(_) => Some("convert"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<AwaitPayment> for TrialMissingPaymentMethod {
    fn from(value: AwaitPayment) -> Self {
        Self::AwaitPayment(value)
    }
}

impl From<CancelWithoutPaymentMethod> for TrialMissingPaymentMethod {
    fn from(value: CancelWithoutPaymentMethod) -> Self {
        Self::Cancel(value)
    }
}

impl From<SwitchWithoutPaymentMethod> for TrialMissingPaymentMethod {
    fn from(value: SwitchWithoutPaymentMethod) -> Self {
        Self::Switch(value)
    }
}

impl From<ConvertWithoutPaymentMethod> for TrialMissingPaymentMethod {
    fn from(value: ConvertWithoutPaymentMethod) -> Self {
        Self::Convert(value)
    }
}

impl Serialize for TrialMissingPaymentMethod {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AwaitPayment(value) => {
                codec::internally_tagged(serializer, "type", "await_payment", value)
            }
            Self::Cancel(value) => codec::internally_tagged(serializer, "type", "cancel", value),
            Self::Switch(value) => codec::internally_tagged(serializer, "type", "switch", value),
            Self::Convert(value) => codec::internally_tagged(serializer, "type", "convert", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for TrialMissingPaymentMethod {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "await_payment" => Self::AwaitPayment(codec::from_value(value)?),
            "cancel" => Self::Cancel(codec::from_value(value)?),
            "switch" => Self::Switch(codec::from_value(value)?),
            "convert" => Self::Convert(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
