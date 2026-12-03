// this file is @generated
use super::feature_value_type::FeatureValueType;

/// What a `VALUE` feature holds.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureValueSpec {
    /// Numbers: which way is better, for Raise to and Cap at.
    pub higher_is_better: Option<bool>,

    /// Select: the allowed values, worst first when `ordered`.
    pub options: Option<Vec<String>>,

    pub ordered: Option<bool>,

    pub r#type: FeatureValueType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FeatureValueSpec {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(r#type: impl Into<FeatureValueType>) -> Self {
        Self {
            higher_is_better: None,
            options: None,
            ordered: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `higher_is_better`.
    #[must_use]
    pub fn higher_is_better(mut self, higher_is_better: impl Into<bool>) -> Self {
        self.higher_is_better = Some(higher_is_better.into());
        self
    }

    /// Sets `options`.
    #[must_use]
    pub fn options(mut self, options: impl Into<Vec<String>>) -> Self {
        self.options = Some(options.into());
        self
    }

    /// Sets `ordered`.
    #[must_use]
    pub fn ordered(mut self, ordered: impl Into<bool>) -> Self {
        self.ordered = Some(ordered.into());
        self
    }
}

impl crate::models::codec::Decode for FeatureValueSpec {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("higher_is_better")?;
        let field_1 = fields.optional("options")?;
        let field_2 = fields.optional("ordered")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            higher_is_better: field_0,
            options: field_1,
            ordered: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FeatureValueSpec {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "higher_is_better", &self.higher_is_better)?;
        crate::models::codec::put_some(out, "options", &self.options)?;
        crate::models::codec::put_some(out, "ordered", &self.ordered)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FeatureValueSpec {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FeatureValueSpec {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
