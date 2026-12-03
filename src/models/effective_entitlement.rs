// this file is @generated
use super::{
    effective_entitlement_value::EffectiveEntitlementValue, feature_ref::FeatureRef,
    subscription_grant::SubscriptionGrant,
};

/// Merged entitlement value for a feature for a specific customer, enriched with live usage data.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EffectiveEntitlement {
    pub feature: FeatureRef,

    /// On a subscription's entitlements, when another subscription decides the value.
    pub own_grant: Option<SubscriptionGrant>,

    pub value: EffectiveEntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EffectiveEntitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: FeatureRef, value: impl Into<EffectiveEntitlementValue>) -> Self {
        Self {
            feature,
            own_grant: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EffectiveEntitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("feature")?;
        let field_1 = fields.optional("own_grant")?;
        let field_2 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            feature: field_0,
            own_grant: field_1,
            value: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EffectiveEntitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "own_grant", &self.own_grant)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EffectiveEntitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EffectiveEntitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
