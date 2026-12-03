// this file is @generated
use super::{
    discard_reason::DiscardReason, entitlement_condition::EntitlementCondition,
    entitlement_effect::EntitlementEffect, entitlement_id::EntitlementId,
    entitlement_tier::EntitlementTier, entitlement_value::EntitlementValue,
};

/// One row's part in a level's value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementContribution {
    pub condition: Option<EntitlementCondition>,

    pub discarded: Option<DiscardReason>,

    pub effect: EntitlementEffect,

    pub entitlement_id: EntitlementId,

    pub policy_override: bool,

    pub quantity: i32,

    /// The value after this row; absent when it was discarded.
    pub running: Option<EntitlementValue>,

    /// The entity holding the row, as `<type>:<id>`.
    pub source: String,

    pub source_name: Option<String>,

    pub tier: EntitlementTier,

    /// A limit counted per unit of a managed quantity: the units held, which multiply `value`.
    pub units: Option<i32>,

    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementContribution {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        effect: impl Into<EntitlementEffect>,
        entitlement_id: impl Into<EntitlementId>,
        policy_override: bool,
        quantity: i32,
        source: impl Into<String>,
        tier: impl Into<EntitlementTier>,
        value: impl Into<EntitlementValue>,
    ) -> Self {
        Self {
            condition: None,
            discarded: None,
            effect: effect.into(),
            entitlement_id: entitlement_id.into(),
            policy_override,
            quantity,
            running: None,
            source: source.into(),
            source_name: None,
            tier: tier.into(),
            units: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementContribution {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("condition")?;
        let field_1 = fields.optional("discarded")?;
        let field_2 = fields.required("effect")?;
        let field_3 = fields.required("entitlement_id")?;
        let field_4 = fields.required("policy_override")?;
        let field_5 = fields.required("quantity")?;
        let field_6 = fields.optional("running")?;
        let field_7 = fields.required("source")?;
        let field_8 = fields.optional("source_name")?;
        let field_9 = fields.required("tier")?;
        let field_10 = fields.optional("units")?;
        let field_11 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            discarded: field_1,
            effect: field_2,
            entitlement_id: field_3,
            policy_override: field_4,
            quantity: field_5,
            running: field_6,
            source: field_7,
            source_name: field_8,
            tier: field_9,
            units: field_10,
            value: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementContribution {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        crate::models::codec::put_some(out, "discarded", &self.discarded)?;
        out.put("effect", &self.effect)?;
        out.put("entitlement_id", &self.entitlement_id)?;
        out.put("policy_override", &self.policy_override)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "running", &self.running)?;
        out.put("source", &self.source)?;
        crate::models::codec::put_some(out, "source_name", &self.source_name)?;
        out.put("tier", &self.tier)?;
        crate::models::codec::put_some(out, "units", &self.units)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementContribution {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementContribution {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
