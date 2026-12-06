// this file is @generated

/// A feature: access with no `value`, or a limit (a decimal or `unlimited`) or a value.
#[derive(Clone, Debug, PartialEq)]
pub struct RequestFeature {
    /// The feature, by code or id.
    pub feature: String,

    /// Asks for a trial of so many days (1 to 365).
    pub trial_days: Option<Option<i32>>,

    /// `feature`: names this variant of `CreateFeatureRequestItem`.
    pub r#type: String,

    pub value: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RequestFeature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: impl Into<String>) -> Self {
        Self {
            feature: feature.into(),
            trial_days: None,
            r#type: "feature".into(),
            value: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `trial_days`.
    #[must_use]
    pub fn trial_days(mut self, trial_days: impl Into<i32>) -> Self {
        self.trial_days = Some(Some(trial_days.into()));
        self
    }

    /// Sends `trial_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_trial_days(mut self) -> Self {
        self.trial_days = Some(None);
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

impl crate::models::codec::Decode for RequestFeature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("feature")?;
        let field_1 = fields.nullable("trial_days")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.nullable("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            feature: field_0,
            trial_days: field_1,
            r#type: field_2,
            value: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RequestFeature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "trial_days", &self.trial_days)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RequestFeature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RequestFeature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
