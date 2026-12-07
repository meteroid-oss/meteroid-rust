// this file is @generated
use super::{
    entitlement_value::EntitlementValue, level_resource::LevelResource,
    subscription_ref::SubscriptionRef,
};

/// What this subscription's own rows grant on a level another subscription decides.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OwnGrant {
    /// The name of the deciding subscription's plan.
    pub deciding_plan_name: Option<String>,

    /// The resource the deciding subscription is for; absent for a subscription of the customer
    /// as a whole.
    pub deciding_resource: Option<LevelResource>,

    pub deciding_subscription: SubscriptionRef,

    /// Absent when it includes the feature through its product alone.
    pub value: Option<EntitlementValue>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OwnGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(deciding_subscription: SubscriptionRef) -> Self {
        Self {
            deciding_plan_name: None,
            deciding_resource: None,
            deciding_subscription,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OwnGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("deciding_plan_name")?;
        let field_1 = fields.optional("deciding_resource")?;
        let field_2 = fields.required("deciding_subscription")?;
        let field_3 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            deciding_plan_name: field_0,
            deciding_resource: field_1,
            deciding_subscription: field_2,
            value: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OwnGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "deciding_plan_name", &self.deciding_plan_name)?;
        crate::models::codec::put_some(out, "deciding_resource", &self.deciding_resource)?;
        out.put("deciding_subscription", &self.deciding_subscription)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OwnGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OwnGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
