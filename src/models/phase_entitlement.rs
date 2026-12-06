// this file is @generated
use super::{
    entitlement_effect::EntitlementEffect, entitlement_value::EntitlementValue,
    feature_ref::FeatureRef,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseEntitlement {
    pub effect: EntitlementEffect,

    pub feature: FeatureRef,

    pub months: Option<i32>,

    /// `entitlement`: names this variant of `PhasePromotion`.
    pub r#type: String,

    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseEntitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        effect: impl Into<EntitlementEffect>,
        feature: FeatureRef,
        value: impl Into<EntitlementValue>,
    ) -> Self {
        Self {
            effect: effect.into(),
            feature,
            months: None,
            r#type: "entitlement".into(),
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `months`.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(months.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseEntitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("effect")?;
        let field_1 = fields.required("feature")?;
        let field_2 = fields.optional("months")?;
        let field_3 = fields.required("type")?;
        let field_4 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            effect: field_0,
            feature: field_1,
            months: field_2,
            r#type: field_3,
            value: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseEntitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("effect", &self.effect)?;
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "months", &self.months)?;
        out.put("type", &self.r#type)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseEntitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseEntitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
