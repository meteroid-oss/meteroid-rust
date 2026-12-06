// this file is @generated
use super::{
    entitlement_effect::EntitlementEffect, entitlement_value::EntitlementValue,
    feature_ref::FeatureRef, offer_grant_id::OfferGrantId, offer_grant_window::OfferGrantWindow,
};

/// A feature's value given for the window.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferEntitlementGrant {
    /// How the value combines with the plan's: a subscription's row replaces it (`set`).
    pub effect: EntitlementEffect,

    pub feature: FeatureRef,

    pub id: OfferGrantId,

    /// `entitlement`: names this variant of `OfferGrant`.
    pub r#type: String,

    pub value: EntitlementValue,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferEntitlementGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        effect: impl Into<EntitlementEffect>,
        feature: FeatureRef,
        id: impl Into<OfferGrantId>,
        value: impl Into<EntitlementValue>,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            effect: effect.into(),
            feature,
            id: id.into(),
            r#type: "entitlement".into(),
            value: value.into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferEntitlementGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("effect")?;
        let field_1 = fields.required("feature")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("type")?;
        let field_4 = fields.required("value")?;
        let field_5 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            effect: field_0,
            feature: field_1,
            id: field_2,
            r#type: field_3,
            value: field_4,
            window: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferEntitlementGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("effect", &self.effect)?;
        out.put("feature", &self.feature)?;
        out.put("id", &self.id)?;
        out.put("type", &self.r#type)?;
        out.put("value", &self.value)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferEntitlementGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferEntitlementGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
