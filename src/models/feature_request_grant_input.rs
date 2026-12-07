// this file is @generated

/// An override to grant for a requested feature.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureRequestGrantInput {
    /// The requested feature, by code or id.
    pub feature: String,

    /// When the override ends: left out, after the trial asked for (else never); `null`, never.
    pub valid_until: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// In place of the value asked for.
    pub value: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FeatureRequestGrantInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: impl Into<String>) -> Self {
        Self {
            feature: feature.into(),
            valid_until: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `valid_until`.
    #[must_use]
    pub fn valid_until(mut self, valid_until: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.valid_until = Some(Some(valid_until.into()));
        self
    }

    /// Sends `valid_until` as `null`, clearing it.
    #[must_use]
    pub fn clear_valid_until(mut self) -> Self {
        self.valid_until = Some(None);
        self
    }

    /// Sets `value`.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(Some(value.into()));
        self
    }

    /// Sends `value` as `null`, clearing it.
    #[must_use]
    pub fn clear_value(mut self) -> Self {
        self.value = Some(None);
        self
    }
}

impl crate::models::codec::Decode for FeatureRequestGrantInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("feature")?;
        let field_1 = fields.nullable("valid_until")?;
        let field_2 = fields.nullable("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            feature: field_0,
            valid_until: field_1,
            value: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FeatureRequestGrantInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "valid_until", &self.valid_until)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FeatureRequestGrantInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FeatureRequestGrantInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
