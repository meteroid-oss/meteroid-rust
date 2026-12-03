// this file is @generated
use super::{
    metered_entitlement_spec::MeteredEntitlementSpec,
    metered_entitlement_usage::MeteredEntitlementUsage,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeteredEffectiveEntitlementValue {
    pub spec: MeteredEntitlementSpec,

    pub r#type: String,

    pub usage: MeteredEntitlementUsage,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeteredEffectiveEntitlementValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(spec: MeteredEntitlementSpec, usage: MeteredEntitlementUsage) -> Self {
        Self {
            spec,
            r#type: "METERED".into(),
            usage,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MeteredEffectiveEntitlementValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("spec")?;
        let field_1 = fields.required("type")?;
        let field_2 = fields.required("usage")?;
        let rest = fields.rest()?;
        Ok(Self {
            spec: field_0,
            r#type: field_1,
            usage: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MeteredEffectiveEntitlementValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("spec", &self.spec)?;
        out.put("type", &self.r#type)?;
        out.put("usage", &self.usage)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeteredEffectiveEntitlementValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeteredEffectiveEntitlementValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
