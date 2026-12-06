// this file is @generated
use super::feature_value_type::FeatureValueType;

/// A value: a number, a text, one of a select's options, or any JSON.
#[derive(Clone, Debug, PartialEq)]
pub struct ValueFeature {
    /// A number's direction: a higher one is the better grant (true by default).
    pub higher_is_better: Option<bool>,

    /// A select's options, distinct; one a row still holds cannot be removed.
    pub options: Option<Vec<String>>,

    /// A select's options rank its grants, the last the best (false by default).
    pub ordered: Option<bool>,

    /// `value`: names this variant of `FeatureType`.
    pub r#type: String,

    pub value_type: FeatureValueType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ValueFeature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(value_type: impl Into<FeatureValueType>) -> Self {
        Self {
            higher_is_better: None,
            options: None,
            ordered: None,
            r#type: "value".into(),
            value_type: value_type.into(),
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

impl crate::models::codec::Decode for ValueFeature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("higher_is_better")?;
        let field_1 = fields.optional("options")?;
        let field_2 = fields.optional("ordered")?;
        let field_3 = fields.required("type")?;
        let field_4 = fields.required("value_type")?;
        let rest = fields.rest()?;
        Ok(Self {
            higher_is_better: field_0,
            options: field_1,
            ordered: field_2,
            r#type: field_3,
            value_type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ValueFeature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "higher_is_better", &self.higher_is_better)?;
        crate::models::codec::put_some(out, "options", &self.options)?;
        crate::models::codec::put_some(out, "ordered", &self.ordered)?;
        out.put("type", &self.r#type)?;
        out.put("value_type", &self.value_type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ValueFeature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ValueFeature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
