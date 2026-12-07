// this file is @generated
use super::feature_ref::FeatureRef;

/// A feature asked for: access, a trial, or more of a limit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RequestedFeature {
    /// The customer override accepting the request granted for this feature.
    pub entitlement_id: Option<String>,

    pub feature: FeatureRef,

    pub id: String,

    /// A trial: the override granted ends after so many days.
    pub trial_days: Option<i32>,

    /// `feature`: names this variant of `FeatureRequestItem`.
    pub r#type: String,

    /// A limit (a decimal or `unlimited`) or a value; none asks for access.
    pub value: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RequestedFeature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: FeatureRef, id: impl Into<String>) -> Self {
        Self {
            entitlement_id: None,
            feature,
            id: id.into(),
            trial_days: None,
            r#type: "feature".into(),
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RequestedFeature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("entitlement_id")?;
        let field_1 = fields.required("feature")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.optional("trial_days")?;
        let field_4 = fields.required("type")?;
        let field_5 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            entitlement_id: field_0,
            feature: field_1,
            id: field_2,
            trial_days: field_3,
            r#type: field_4,
            value: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RequestedFeature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "entitlement_id", &self.entitlement_id)?;
        out.put("feature", &self.feature)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "trial_days", &self.trial_days)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RequestedFeature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RequestedFeature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
