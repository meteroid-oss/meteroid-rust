// this file is @generated
use super::{
    direction::Direction, document::Document, early_termination::EarlyTermination,
    preview_part::PreviewPart, subscription::Subscription, timeline_effect::TimelineEffect,
    when_type::WhenType,
};

/// What a change would do, nothing written.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ChangePreview {
    /// Which way it goes.
    pub direction: Direction,

    /// The documents it would issue: the invoice and credit note when it applies, the renewal
    /// under it.
    pub documents: Vec<Document>,

    /// A cancellation ending its contract term early: what that bills. Absent otherwise.
    pub early_termination: Option<EarlyTermination>,

    /// The day it would take effect.
    pub effective_date: chrono::NaiveDate,

    /// True when a part of the preview could not be priced and is left out (`missing` names
    /// it): `documents` then never reads as the change billing nothing.
    pub incomplete: bool,

    /// What is left out, when `incomplete`.
    pub missing: Option<Vec<PreviewPart>>,

    /// The subscription as it would read once the change is in force: its plan and option,
    /// charges, add-ons, quantities, levels, minimum and MRR.
    pub subscription_after: Subscription,

    /// What the change does to the subscription's timeline (its phases, dated add-ons and
    /// discounts, renewal), when one follows it: each written again over the change.
    pub timeline: Option<TimelineEffect>,

    /// When it takes effect, as asked or as its rules decide.
    pub when: WhenType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChangePreview {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        direction: impl Into<Direction>,
        documents: Vec<Document>,
        effective_date: chrono::NaiveDate,
        incomplete: bool,
        subscription_after: Subscription,
        when: impl Into<WhenType>,
    ) -> Self {
        Self {
            direction: direction.into(),
            documents,
            early_termination: None,
            effective_date,
            incomplete,
            missing: None,
            subscription_after,
            timeline: None,
            when: when.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ChangePreview {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("direction")?;
        let field_1 = fields.required("documents")?;
        let field_2 = fields.optional("early_termination")?;
        let field_3 = fields.required("effective_date")?;
        let field_4 = fields.required("incomplete")?;
        let field_5 = fields.optional("missing")?;
        let field_6 = fields.required("subscription_after")?;
        let field_7 = fields.optional("timeline")?;
        let field_8 = fields.required("when")?;
        let rest = fields.rest()?;
        Ok(Self {
            direction: field_0,
            documents: field_1,
            early_termination: field_2,
            effective_date: field_3,
            incomplete: field_4,
            missing: field_5,
            subscription_after: field_6,
            timeline: field_7,
            when: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChangePreview {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("direction", &self.direction)?;
        out.put("documents", &self.documents)?;
        crate::models::codec::put_some(out, "early_termination", &self.early_termination)?;
        out.put("effective_date", &self.effective_date)?;
        out.put("incomplete", &self.incomplete)?;
        crate::models::codec::put_some(out, "missing", &self.missing)?;
        out.put("subscription_after", &self.subscription_after)?;
        crate::models::codec::put_some(out, "timeline", &self.timeline)?;
        out.put("when", &self.when)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChangePreview {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChangePreview {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
