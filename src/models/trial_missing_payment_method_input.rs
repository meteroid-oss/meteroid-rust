// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    await_payment::AwaitPayment, cancel_without_payment_method::CancelWithoutPaymentMethod,
    convert_without_payment_method::ConvertWithoutPaymentMethod,
    switch_without_payment_method_input::SwitchWithoutPaymentMethodInput,
};
use crate::models::codec;

/// What a converting trial's end does without a payment method, as written: `switch` names its
/// plan.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TrialMissingPaymentMethodInput {
    AwaitPayment(AwaitPayment),
    Cancel(CancelWithoutPaymentMethod),
    Switch(SwitchWithoutPaymentMethodInput),
    Convert(ConvertWithoutPaymentMethod),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl TrialMissingPaymentMethodInput {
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

impl From<AwaitPayment> for TrialMissingPaymentMethodInput {
    fn from(value: AwaitPayment) -> Self {
        Self::AwaitPayment(value)
    }
}

impl From<CancelWithoutPaymentMethod> for TrialMissingPaymentMethodInput {
    fn from(value: CancelWithoutPaymentMethod) -> Self {
        Self::Cancel(value)
    }
}

impl From<SwitchWithoutPaymentMethodInput> for TrialMissingPaymentMethodInput {
    fn from(value: SwitchWithoutPaymentMethodInput) -> Self {
        Self::Switch(value)
    }
}

impl From<ConvertWithoutPaymentMethod> for TrialMissingPaymentMethodInput {
    fn from(value: ConvertWithoutPaymentMethod) -> Self {
        Self::Convert(value)
    }
}

impl Serialize for TrialMissingPaymentMethodInput {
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

impl<'de> Deserialize<'de> for TrialMissingPaymentMethodInput {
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
