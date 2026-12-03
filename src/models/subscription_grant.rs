// this file is @generated
use super::entitlement_value::EntitlementValue;

/// What a subscription's own rows grant on a level another subscription decides: "grants 1k;
/// Pro on the customer decides 10k".
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionGrant {
    pub deciding_plan_name: Option<String>,

    /// The deciding subscription's resource (`site=s1`); absent for the customer's own.
    pub deciding_resource_path: Option<String>,

    pub deciding_subscription_id: String,

    /// Absent when the subscription includes the feature through its product alone.
    pub value: Option<EntitlementValue>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(deciding_subscription_id: impl Into<String>) -> Self {
        Self {
            deciding_plan_name: None,
            deciding_resource_path: None,
            deciding_subscription_id: deciding_subscription_id.into(),
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("deciding_plan_name")?;
        let field_1 = fields.optional("deciding_resource_path")?;
        let field_2 = fields.required("deciding_subscription_id")?;
        let field_3 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            deciding_plan_name: field_0,
            deciding_resource_path: field_1,
            deciding_subscription_id: field_2,
            value: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "deciding_plan_name", &self.deciding_plan_name)?;
        crate::models::codec::put_some(
            out,
            "deciding_resource_path",
            &self.deciding_resource_path,
        )?;
        out.put("deciding_subscription_id", &self.deciding_subscription_id)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
