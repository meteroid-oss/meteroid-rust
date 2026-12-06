// this file is @generated
use super::{
    catalog_key::CatalogKey, entitlement_effect::EntitlementEffect,
    entitlement_value::EntitlementValue,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseEntitlementInput {
    /// `set` when left out.
    pub effect: Option<Option<EntitlementEffect>>,

    /// The feature, by code or id (or as read).
    pub feature: CatalogKey,

    /// 1 to 120, shorter than the phase; the whole phase when left out.
    pub months: Option<Option<i32>>,

    /// `entitlement`: names this variant of `PhasePromotionInput`.
    pub r#type: String,

    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseEntitlementInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: impl Into<CatalogKey>, value: impl Into<EntitlementValue>) -> Self {
        Self {
            effect: None,
            feature: feature.into(),
            months: None,
            r#type: "entitlement".into(),
            value: value.into(),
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

    /// Sets `months`.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(Some(months.into()));
        self
    }

    /// Sends `months` as `null`, clearing it.
    #[must_use]
    pub fn clear_months(mut self) -> Self {
        self.months = Some(None);
        self
    }
}

impl crate::models::codec::Decode for PhaseEntitlementInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("effect")?;
        let field_1 = fields.required("feature")?;
        let field_2 = fields.nullable("months")?;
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

impl crate::models::codec::Encode for PhaseEntitlementInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "effect", &self.effect)?;
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "months", &self.months)?;
        out.put("type", &self.r#type)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseEntitlementInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseEntitlementInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
