// this file is @generated
use super::{timeline_change_effect::TimelineChangeEffect, timeline_owner_type::TimelineOwnerType};

/// An entry of the timeline a change rewrites, and what the change does to it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TimelineEntry {
    pub date: chrono::NaiveDate,

    /// The inactive terms, or why it was dropped.
    pub details: Option<Vec<String>>,

    pub effect: TimelineChangeEffect,

    pub label: String,

    pub owner_id: Option<String>,

    pub owner_type: TimelineOwnerType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineEntry {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        date: chrono::NaiveDate,
        effect: impl Into<TimelineChangeEffect>,
        label: impl Into<String>,
        owner_type: impl Into<TimelineOwnerType>,
    ) -> Self {
        Self {
            date,
            details: None,
            effect: effect.into(),
            label: label.into(),
            owner_id: None,
            owner_type: owner_type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TimelineEntry {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("date")?;
        let field_1 = fields.optional("details")?;
        let field_2 = fields.required("effect")?;
        let field_3 = fields.required("label")?;
        let field_4 = fields.optional("owner_id")?;
        let field_5 = fields.required("owner_type")?;
        let rest = fields.rest()?;
        Ok(Self {
            date: field_0,
            details: field_1,
            effect: field_2,
            label: field_3,
            owner_id: field_4,
            owner_type: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineEntry {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("date", &self.date)?;
        crate::models::codec::put_some(out, "details", &self.details)?;
        out.put("effect", &self.effect)?;
        out.put("label", &self.label)?;
        crate::models::codec::put_some(out, "owner_id", &self.owner_id)?;
        out.put("owner_type", &self.owner_type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineEntry {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineEntry {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
