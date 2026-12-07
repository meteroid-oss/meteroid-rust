// this file is @generated
use super::{
    document::Document, preview_part::PreviewPart, subscription::Subscription,
    trial_status::TrialStatus,
};

/// What ending a trial today would do, nothing written.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TrialEndPreview {
    /// What it would issue today: the opening invoice of a conversion, or what a switch of plan
    /// issues.
    pub documents: Vec<Document>,

    /// The day it would end: today.
    pub effective_date: chrono::NaiveDate,

    /// True when a part of the preview could not be priced and is left out (`missing` names it).
    pub incomplete: bool,

    /// What is left out, when `incomplete`.
    pub missing: Option<Vec<PreviewPart>>,

    /// Where it would stand: its end action applied today (one awaiting a decision converts).
    pub status: TrialStatus,

    /// The subscription as it would read once its trial ended.
    pub subscription_after: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TrialEndPreview {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        documents: Vec<Document>,
        effective_date: chrono::NaiveDate,
        incomplete: bool,
        status: impl Into<TrialStatus>,
        subscription_after: Subscription,
    ) -> Self {
        Self {
            documents,
            effective_date,
            incomplete,
            missing: None,
            status: status.into(),
            subscription_after,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TrialEndPreview {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("documents")?;
        let field_1 = fields.required("effective_date")?;
        let field_2 = fields.required("incomplete")?;
        let field_3 = fields.optional("missing")?;
        let field_4 = fields.required("status")?;
        let field_5 = fields.required("subscription_after")?;
        let rest = fields.rest()?;
        Ok(Self {
            documents: field_0,
            effective_date: field_1,
            incomplete: field_2,
            missing: field_3,
            status: field_4,
            subscription_after: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TrialEndPreview {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("documents", &self.documents)?;
        out.put("effective_date", &self.effective_date)?;
        out.put("incomplete", &self.incomplete)?;
        crate::models::codec::put_some(out, "missing", &self.missing)?;
        out.put("status", &self.status)?;
        out.put("subscription_after", &self.subscription_after)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TrialEndPreview {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TrialEndPreview {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
