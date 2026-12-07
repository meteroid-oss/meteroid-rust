// this file is @generated
use super::{
    add_on_end::AddOnEnd, add_on_id::AddOnId, subscription_add_on_id::SubscriptionAddOnId,
    timeline_item_id::TimelineItemId,
};

/// An add-on for a window: three months of an assistant, a free trial of one converting to paid.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DatedAddOn {
    pub add_on: AddOnId,

    pub at_end: AddOnEnd,

    /// Exclusive.
    pub end_date: chrono::NaiveDate,

    pub free: bool,

    pub id: TimelineItemId,

    pub label: Option<String>,

    pub prorated: bool,

    pub reason: Option<String>,

    pub start_date: chrono::NaiveDate,

    pub subscription_add_on: SubscriptionAddOnId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DatedAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_on: impl Into<AddOnId>,
        at_end: impl Into<AddOnEnd>,
        end_date: chrono::NaiveDate,
        free: bool,
        id: impl Into<TimelineItemId>,
        prorated: bool,
        start_date: chrono::NaiveDate,
        subscription_add_on: impl Into<SubscriptionAddOnId>,
    ) -> Self {
        Self {
            add_on: add_on.into(),
            at_end: at_end.into(),
            end_date,
            free,
            id: id.into(),
            label: None,
            prorated,
            reason: None,
            start_date,
            subscription_add_on: subscription_add_on.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DatedAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.required("at_end")?;
        let field_2 = fields.required("end_date")?;
        let field_3 = fields.required("free")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.optional("label")?;
        let field_6 = fields.required("prorated")?;
        let field_7 = fields.optional("reason")?;
        let field_8 = fields.required("start_date")?;
        let field_9 = fields.required("subscription_add_on")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            at_end: field_1,
            end_date: field_2,
            free: field_3,
            id: field_4,
            label: field_5,
            prorated: field_6,
            reason: field_7,
            start_date: field_8,
            subscription_add_on: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DatedAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        out.put("at_end", &self.at_end)?;
        out.put("end_date", &self.end_date)?;
        out.put("free", &self.free)?;
        out.put("id", &self.id)?;
        out.put("label", &self.label)?;
        out.put("prorated", &self.prorated)?;
        out.put("reason", &self.reason)?;
        out.put("start_date", &self.start_date)?;
        out.put("subscription_add_on", &self.subscription_add_on)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DatedAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DatedAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
