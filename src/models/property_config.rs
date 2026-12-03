// this file is @generated
use super::select_option::SelectOption;

/// Type-specific configuration. Only the fields relevant to `property_type` are interpreted.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropertyConfig {
    pub max: Option<f64>,

    /// Maximum length for `TEXT`.
    pub max_length: Option<i32>,

    /// Inclusive numeric bounds for `NUMBER`.
    pub min: Option<f64>,

    /// Allowed choices for `SINGLE_SELECT` / `MULTI_SELECT`.
    pub options: Option<Vec<SelectOption>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PropertyConfig {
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
    pub fn options(mut self, options: impl Into<Vec<SelectOption>>) -> Self {
        self.options = Some(options.into());
        self
    }
}

impl crate::models::codec::Decode for PropertyConfig {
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

impl crate::models::codec::Encode for PropertyConfig {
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

impl serde::Serialize for PropertyConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PropertyConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
