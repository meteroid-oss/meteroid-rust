// this file is @generated
use super::{portal_actions::PortalActions, portal_policy_id::PortalPolicyId};

/// How the customer portal treats a new subscription (a plan feature).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubscriptionPortalInput {
    /// Actions set for this subscription over the policy it follows; an action left out is as
    /// the policy sets it.
    pub actions: Option<PortalActions>,

    /// A portal policy of yours, `ppol_…`, in place of its plan's default; the plan's default
    /// when left out.
    pub policy_id: Option<Option<PortalPolicyId>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionPortalInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            actions: None,
            policy_id: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `actions`.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<PortalActions>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Sets `policy_id`.
    #[must_use]
    pub fn policy_id(mut self, policy_id: impl Into<PortalPolicyId>) -> Self {
        self.policy_id = Some(Some(policy_id.into()));
        self
    }

    /// Sends `policy_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_policy_id(mut self) -> Self {
        self.policy_id = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SubscriptionPortalInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("actions")?;
        let field_1 = fields.nullable("policy_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            actions: field_0,
            policy_id: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionPortalInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "actions", &self.actions)?;
        crate::models::codec::put_some(out, "policy_id", &self.policy_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionPortalInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionPortalInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
