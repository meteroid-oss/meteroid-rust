// this file is @generated
use super::config_value::ConfigValue;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ConfigEffectiveEntitlementValue {
    pub r#type: String,

    pub value: ConfigValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ConfigEffectiveEntitlementValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(value: impl Into<ConfigValue>) -> Self {
        Self {
            r#type: "CONFIG".into(),
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ConfigEffectiveEntitlementValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("type")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            r#type: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ConfigEffectiveEntitlementValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("type", &self.r#type)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ConfigEffectiveEntitlementValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ConfigEffectiveEntitlementValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
