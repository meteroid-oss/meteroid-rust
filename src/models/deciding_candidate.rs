// this file is @generated
use super::{
    entitlement_value::EntitlementValue, level_resource::LevelResource,
    subscription_ref::SubscriptionRef,
};

/// A subscription including the feature at the level, with the value its rows give there.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DecidingCandidate {
    /// The resource it is for; absent for a subscription of the customer as a whole.
    pub resource: Option<LevelResource>,

    pub subscription: SubscriptionRef,

    pub value: Option<EntitlementValue>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DecidingCandidate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(subscription: SubscriptionRef) -> Self {
        Self {
            resource: None,
            subscription,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DecidingCandidate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("resource")?;
        let field_1 = fields.required("subscription")?;
        let field_2 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            resource: field_0,
            subscription: field_1,
            value: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DecidingCandidate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DecidingCandidate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DecidingCandidate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
