// this file is @generated
use super::{portal_actions::PortalActions, portal_policy_id::PortalPolicyId};

/// How the customer portal treats the subscription: its own portal policy, if any, and the
/// actions it sets over the policy it follows.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionPortal {
    /// What the customer may do in the portal, every action: its policy with `actions` over it.
    /// Answered by the single read (`GET /subscriptions/{id_or_external_id}`) only.
    pub access: Option<PortalActions>,

    /// The actions it sets over the policy; the others are as the policy sets them.
    pub actions: PortalActions,

    /// Its own portal policy, `ppol_…`; null when it follows its plan's default.
    pub policy_id: Option<PortalPolicyId>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionPortal {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(actions: PortalActions) -> Self {
        Self {
            access: None,
            actions,
            policy_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionPortal {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("access")?;
        let field_1 = fields.required("actions")?;
        let field_2 = fields.optional("policy_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            access: field_0,
            actions: field_1,
            policy_id: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionPortal {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "access", &self.access)?;
        out.put("actions", &self.actions)?;
        out.put("policy_id", &self.policy_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionPortal {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionPortal {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
