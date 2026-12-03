// this file is @generated
use super::{
    effective_entitlement_value::EffectiveEntitlementValue, feature_ref::FeatureRef,
    feature_scope::FeatureScope, snapshot_level::SnapshotLevel,
};

/// `feature` and `value` keep the shape of the earlier list; `scope` and `levels` add each level.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SnapshotEntitlement {
    pub feature: FeatureRef,

    pub levels: Vec<SnapshotLevel>,

    pub scope: FeatureScope,

    /// The feature's own level's value capped by the others, with its usage: always present.
    pub value: EffectiveEntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SnapshotEntitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        feature: FeatureRef,
        levels: Vec<SnapshotLevel>,
        scope: impl Into<FeatureScope>,
        value: impl Into<EffectiveEntitlementValue>,
    ) -> Self {
        Self {
            feature,
            levels,
            scope: scope.into(),
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SnapshotEntitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("feature")?;
        let field_1 = fields.required("levels")?;
        let field_2 = fields.required("scope")?;
        let field_3 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            feature: field_0,
            levels: field_1,
            scope: field_2,
            value: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SnapshotEntitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("feature", &self.feature)?;
        out.put("levels", &self.levels)?;
        out.put("scope", &self.scope)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SnapshotEntitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SnapshotEntitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
