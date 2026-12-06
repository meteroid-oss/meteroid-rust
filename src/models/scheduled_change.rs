// this file is @generated
use super::{
    amendment_summary::AmendmentSummary, plan_ref::PlanRef,
    scheduled_change_type::ScheduledChangeType, scheduled_event_id::ScheduledEventId,
};

/// A change waiting for its date.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ScheduledChange {
    /// What an amendment adds and removes.
    pub amendment: Option<AmendmentSummary>,

    /// The day it takes effect.
    pub effective_date: chrono::NaiveDate,

    /// The scheduled change's id, as a change made answers it in `scheduled_change`.
    pub id: ScheduledEventId,

    /// Asked by the customer, from the portal, rather than by the tenant.
    pub initiated_by_customer: bool,

    /// The plan a plan change moves to.
    pub plan: Option<PlanRef>,

    /// A cancellation's reason.
    pub reason: Option<String>,

    /// What it does.
    pub r#type: ScheduledChangeType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ScheduledChange {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        effective_date: chrono::NaiveDate,
        id: impl Into<ScheduledEventId>,
        initiated_by_customer: bool,
        r#type: impl Into<ScheduledChangeType>,
    ) -> Self {
        Self {
            amendment: None,
            effective_date,
            id: id.into(),
            initiated_by_customer,
            plan: None,
            reason: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ScheduledChange {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("amendment")?;
        let field_1 = fields.required("effective_date")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("initiated_by_customer")?;
        let field_4 = fields.optional("plan")?;
        let field_5 = fields.optional("reason")?;
        let field_6 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amendment: field_0,
            effective_date: field_1,
            id: field_2,
            initiated_by_customer: field_3,
            plan: field_4,
            reason: field_5,
            r#type: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ScheduledChange {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "amendment", &self.amendment)?;
        out.put("effective_date", &self.effective_date)?;
        out.put("id", &self.id)?;
        out.put("initiated_by_customer", &self.initiated_by_customer)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ScheduledChange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ScheduledChange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
