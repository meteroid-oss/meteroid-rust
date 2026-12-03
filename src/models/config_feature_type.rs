// this file is @generated
use super::config_value_type::ConfigValueType;

/// A static, typed configuration value. No metric — resolved synchronously.
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigFeatureType {
    /// Allowed values when `value_type = SELECT`. Empty otherwise.
    pub options: Option<Vec<String>>,

    pub r#type: String,

    /// The feature's value type, fixed at creation.
    pub value_type: ConfigValueType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ConfigFeatureType {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(value_type: impl Into<ConfigValueType>) -> Self {
        Self {
            options: None,
            r#type: "CONFIG".into(),
            value_type: value_type.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `options`.
    #[must_use]
    pub fn options(mut self, options: impl Into<Vec<String>>) -> Self {
        self.options = Some(options.into());
        self
    }
}

impl crate::models::codec::Decode for ConfigFeatureType {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("options")?;
        let field_1 = fields.required("type")?;
        let field_2 = fields.required("value_type")?;
        let rest = fields.rest()?;
        Ok(Self {
            options: field_0,
            r#type: field_1,
            value_type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ConfigFeatureType {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "options", &self.options)?;
        out.put("type", &self.r#type)?;
        out.put("value_type", &self.value_type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ConfigFeatureType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ConfigFeatureType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
