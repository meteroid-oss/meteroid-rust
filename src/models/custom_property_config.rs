// this file is @generated
use super::custom_property_option::CustomPropertyOption;

/// What a value is checked against; only the fields of the property's type are read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomPropertyConfig {
    /// The upper bound of a `number`, inclusive.
    pub max: Option<f64>,

    /// The longest a `text` may be.
    pub max_length: Option<i32>,

    /// The bounds of a `number`, inclusive.
    pub min: Option<f64>,

    /// The choices of a `single_select` or `multi_select`.
    pub options: Option<Vec<CustomPropertyOption>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomPropertyConfig {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            max: None,
            max_length: None,
            min: None,
            options: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `max`.
    #[must_use]
    pub fn max(mut self, max: impl Into<f64>) -> Self {
        self.max = Some(max.into());
        self
    }

    /// Sets `max_length`.
    #[must_use]
    pub fn max_length(mut self, max_length: impl Into<i32>) -> Self {
        self.max_length = Some(max_length.into());
        self
    }

    /// Sets `min`.
    #[must_use]
    pub fn min(mut self, min: impl Into<f64>) -> Self {
        self.min = Some(min.into());
        self
    }

    /// Sets `options`.
    #[must_use]
    pub fn options(mut self, options: impl Into<Vec<CustomPropertyOption>>) -> Self {
        self.options = Some(options.into());
        self
    }
}

impl crate::models::codec::Decode for CustomPropertyConfig {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("max")?;
        let field_1 = fields.optional("max_length")?;
        let field_2 = fields.optional("min")?;
        let field_3 = fields.optional("options")?;
        let rest = fields.rest()?;
        Ok(Self {
            max: field_0,
            max_length: field_1,
            min: field_2,
            options: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomPropertyConfig {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "max", &self.max)?;
        crate::models::codec::put_some(out, "max_length", &self.max_length)?;
        crate::models::codec::put_some(out, "min", &self.min)?;
        crate::models::codec::put_some(out, "options", &self.options)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomPropertyConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomPropertyConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
