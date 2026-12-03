// this file is @generated
use super::{feature_ref::FeatureRef, resolved_entitlement_value::ResolvedEntitlementValue};

/// Merged entitlement value for a feature across the priority hierarchy, without usage data.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ResolvedEntitlement {
    pub feature: FeatureRef,

    pub value: ResolvedEntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ResolvedEntitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: FeatureRef, value: impl Into<ResolvedEntitlementValue>) -> Self {
        Self {
            feature,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ResolvedEntitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("feature")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            feature: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ResolvedEntitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("feature", &self.feature)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ResolvedEntitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ResolvedEntitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
