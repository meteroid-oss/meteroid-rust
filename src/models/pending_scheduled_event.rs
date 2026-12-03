// this file is @generated
use super::{
    plan_version_id::PlanVersionId, scheduled_event_id::ScheduledEventId,
    scheduled_event_type::ScheduledEventType,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PendingScheduledEvent {
    pub cancel_reason: Option<String>,

    pub customer_initiated: bool,

    pub event_type: ScheduledEventType,

    pub id: ScheduledEventId,

    pub new_plan_name: Option<String>,

    pub new_plan_version_id: Option<PlanVersionId>,

    /// Date the event takes effect at the start of
    pub scheduled_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PendingScheduledEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer_initiated: bool,
        event_type: impl Into<ScheduledEventType>,
        id: impl Into<ScheduledEventId>,
        scheduled_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            cancel_reason: None,
            customer_initiated,
            event_type: event_type.into(),
            id: id.into(),
            new_plan_name: None,
            new_plan_version_id: None,
            scheduled_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PendingScheduledEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("cancel_reason")?;
        let field_1 = fields.required("customer_initiated")?;
        let field_2 = fields.required("event_type")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.optional("new_plan_name")?;
        let field_5 = fields.optional("new_plan_version_id")?;
        let field_6 = fields.required("scheduled_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            cancel_reason: field_0,
            customer_initiated: field_1,
            event_type: field_2,
            id: field_3,
            new_plan_name: field_4,
            new_plan_version_id: field_5,
            scheduled_date: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PendingScheduledEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cancel_reason", &self.cancel_reason)?;
        out.put("customer_initiated", &self.customer_initiated)?;
        out.put("event_type", &self.event_type)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "new_plan_name", &self.new_plan_name)?;
        crate::models::codec::put_some(out, "new_plan_version_id", &self.new_plan_version_id)?;
        out.put("scheduled_date", &self.scheduled_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PendingScheduledEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PendingScheduledEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
