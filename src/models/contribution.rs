// this file is @generated
use super::{
    discard_reason::DiscardReason, entitlement_effect::EntitlementEffect,
    entitlement_id::EntitlementId, entitlement_owner::EntitlementOwner,
    entitlement_tier::EntitlementTier, entitlement_value::EntitlementValue,
};

/// A row's part in a level's value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Contribution {
    pub condition: Option<std::collections::HashMap<String, Vec<String>>>,

    pub discarded: Option<DiscardReason>,

    pub effect: EntitlementEffect,

    pub entitlement: EntitlementId,

    pub owner: EntitlementOwner,

    /// The row gives its limit a policy of its own.
    pub policy_override: bool,

    /// An add-on's instances bought; 1 for other rows.
    pub quantity: i32,

    /// The value once this row applied; absent when it changed nothing (`discarded`).
    pub running: Option<EntitlementValue>,

    pub tier: EntitlementTier,

    /// A limit per unit of a managed quantity: the units the deciding subscription holds, which
    /// multiply `value` (`running` is the product).
    pub units: Option<i32>,

    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Contribution {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        effect: impl Into<EntitlementEffect>,
        entitlement: impl Into<EntitlementId>,
        owner: EntitlementOwner,
        policy_override: bool,
        quantity: i32,
        tier: impl Into<EntitlementTier>,
        value: impl Into<EntitlementValue>,
    ) -> Self {
        Self {
            condition: None,
            discarded: None,
            effect: effect.into(),
            entitlement: entitlement.into(),
            owner,
            policy_override,
            quantity,
            running: None,
            tier: tier.into(),
            units: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Contribution {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("condition")?;
        let field_1 = fields.optional("discarded")?;
        let field_2 = fields.required("effect")?;
        let field_3 = fields.required("entitlement")?;
        let field_4 = fields.required("owner")?;
        let field_5 = fields.required("policy_override")?;
        let field_6 = fields.required("quantity")?;
        let field_7 = fields.optional("running")?;
        let field_8 = fields.required("tier")?;
        let field_9 = fields.optional("units")?;
        let field_10 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            discarded: field_1,
            effect: field_2,
            entitlement: field_3,
            owner: field_4,
            policy_override: field_5,
            quantity: field_6,
            running: field_7,
            tier: field_8,
            units: field_9,
            value: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Contribution {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        crate::models::codec::put_some(out, "discarded", &self.discarded)?;
        out.put("effect", &self.effect)?;
        out.put("entitlement", &self.entitlement)?;
        out.put("owner", &self.owner)?;
        out.put("policy_override", &self.policy_override)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "running", &self.running)?;
        out.put("tier", &self.tier)?;
        crate::models::codec::put_some(out, "units", &self.units)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Contribution {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Contribution {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
