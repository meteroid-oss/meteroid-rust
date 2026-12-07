// this file is @generated
use super::{
    entitlement_effect::EntitlementEffect, entitlement_id::EntitlementId,
    entitlement_owner::EntitlementOwner,
};

/// The row the value comes from.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Origin {
    pub effect: EntitlementEffect,

    pub entitlement: EntitlementId,

    pub owner: EntitlementOwner,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Origin {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        effect: impl Into<EntitlementEffect>,
        entitlement: impl Into<EntitlementId>,
        owner: EntitlementOwner,
    ) -> Self {
        Self {
            effect: effect.into(),
            entitlement: entitlement.into(),
            owner,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Origin {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("effect")?;
        let field_1 = fields.required("entitlement")?;
        let field_2 = fields.required("owner")?;
        let rest = fields.rest()?;
        Ok(Self {
            effect: field_0,
            entitlement: field_1,
            owner: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Origin {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("effect", &self.effect)?;
        out.put("entitlement", &self.entitlement)?;
        out.put("owner", &self.owner)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Origin {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Origin {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
