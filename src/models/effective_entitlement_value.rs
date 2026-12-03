// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    app_counted_effective_entitlement_value::AppCountedEffectiveEntitlementValue,
    boolean_effective_entitlement_value::BooleanEffectiveEntitlementValue,
    config_effective_entitlement_value::ConfigEffectiveEntitlementValue,
    credit_balance_effective_entitlement_value::CreditBalanceEffectiveEntitlementValue,
    metered_effective_entitlement_value::MeteredEffectiveEntitlementValue,
    not_entitled_effective_entitlement_value::NotEntitledEffectiveEntitlementValue,
};
use crate::models::codec;

/// SDKs that predate a variant read it as an unknown value rather than failing the response.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum EffectiveEntitlementValue {
    Boolean(BooleanEffectiveEntitlementValue),
    Metered(Box<MeteredEffectiveEntitlementValue>),
    Config(ConfigEffectiveEntitlementValue),
    AppCounted(AppCountedEffectiveEntitlementValue),
    CreditBalance(CreditBalanceEffectiveEntitlementValue),
    NotEntitled(NotEntitledEffectiveEntitlementValue),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl EffectiveEntitlementValue {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Boolean(_) => Some("BOOLEAN"),
            Self::Metered(_) => Some("METERED"),
            Self::Config(_) => Some("CONFIG"),
            Self::AppCounted(_) => Some("APP_COUNTED"),
            Self::CreditBalance(_) => Some("CREDIT_BALANCE"),
            Self::NotEntitled(_) => Some("NOT_ENTITLED"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<BooleanEffectiveEntitlementValue> for EffectiveEntitlementValue {
    fn from(value: BooleanEffectiveEntitlementValue) -> Self {
        Self::Boolean(value)
    }
}

impl From<MeteredEffectiveEntitlementValue> for EffectiveEntitlementValue {
    fn from(value: MeteredEffectiveEntitlementValue) -> Self {
        Self::Metered(Box::new(value))
    }
}

impl From<ConfigEffectiveEntitlementValue> for EffectiveEntitlementValue {
    fn from(value: ConfigEffectiveEntitlementValue) -> Self {
        Self::Config(value)
    }
}

impl From<AppCountedEffectiveEntitlementValue> for EffectiveEntitlementValue {
    fn from(value: AppCountedEffectiveEntitlementValue) -> Self {
        Self::AppCounted(value)
    }
}

impl From<CreditBalanceEffectiveEntitlementValue> for EffectiveEntitlementValue {
    fn from(value: CreditBalanceEffectiveEntitlementValue) -> Self {
        Self::CreditBalance(value)
    }
}

impl From<NotEntitledEffectiveEntitlementValue> for EffectiveEntitlementValue {
    fn from(value: NotEntitledEffectiveEntitlementValue) -> Self {
        Self::NotEntitled(value)
    }
}

impl Serialize for EffectiveEntitlementValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Boolean(value) => codec::internally_tagged(serializer, "type", "BOOLEAN", value),
            Self::Metered(value) => codec::internally_tagged(serializer, "type", "METERED", value),
            Self::Config(value) => codec::internally_tagged(serializer, "type", "CONFIG", value),
            Self::AppCounted(value) => {
                codec::internally_tagged(serializer, "type", "APP_COUNTED", value)
            }
            Self::CreditBalance(value) => {
                codec::internally_tagged(serializer, "type", "CREDIT_BALANCE", value)
            }
            Self::NotEntitled(value) => {
                codec::internally_tagged(serializer, "type", "NOT_ENTITLED", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for EffectiveEntitlementValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "BOOLEAN" => Self::Boolean(codec::from_value(value)?),
            "METERED" => Self::Metered(codec::from_value(value)?),
            "CONFIG" => Self::Config(codec::from_value(value)?),
            "APP_COUNTED" => Self::AppCounted(codec::from_value(value)?),
            "CREDIT_BALANCE" => Self::CreditBalance(codec::from_value(value)?),
            "NOT_ENTITLED" => Self::NotEntitled(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
