// this file is @generated
use super::{
    entitlement_effect::EntitlementEffect, entitlement_value::EntitlementValue,
    offer_grant_window_input::OfferGrantWindowInput,
};

/// A feature's value for the window, as written.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferEntitlementGrantInput {
    /// `set`, the only effect a subscription's row takes, when left out.
    pub effect: Option<Option<EntitlementEffect>>,

    /// The feature, by code or id.
    pub feature: String,

    /// `entitlement`: names this variant of `OfferGrantInput`.
    pub r#type: String,

    pub value: EntitlementValue,

    pub window: OfferGrantWindowInput,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferEntitlementGrantInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        feature: impl Into<String>,
        value: impl Into<EntitlementValue>,
        window: OfferGrantWindowInput,
    ) -> Self {
        Self {
            effect: None,
            feature: feature.into(),
            r#type: "entitlement".into(),
            value: value.into(),
            window,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `effect`.
    #[must_use]
    pub fn effect(mut self, effect: impl Into<EntitlementEffect>) -> Self {
        self.effect = Some(Some(effect.into()));
        self
    }

    /// Sends `effect` as `null`, clearing it.
    #[must_use]
    pub fn clear_effect(mut self) -> Self {
        self.effect = Some(None);
        self
    }
}

impl crate::models::codec::Decode for OfferEntitlementGrantInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("effect")?;
        let field_1 = fields.required("feature")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.required("value")?;
        let field_4 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            effect: field_0,
            feature: field_1,
            r#type: field_2,
            value: field_3,
            window: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferEntitlementGrantInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "effect", &self.effect)?;
        out.put("feature", &self.feature)?;
        out.put("type", &self.r#type)?;
        out.put("value", &self.value)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferEntitlementGrantInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferEntitlementGrantInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
