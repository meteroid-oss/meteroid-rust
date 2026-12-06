// this file is @generated
use super::{customer_ref::CustomerRef, subscription::Subscription, trial_status::TrialStatus};

/// A subscription's trial ended, and where it stands (`status`). Sent again when a trial
/// awaiting a payment or a decision resolves.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TrialEndedEventData {
    pub customer: CustomerRef,

    /// The trial's end, exclusive.
    pub end_date: chrono::NaiveDate,

    /// When it ended.
    pub ended_at: chrono::DateTime<chrono::Utc>,

    /// Where it stands once ended.
    pub status: TrialStatus,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TrialEndedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        end_date: chrono::NaiveDate,
        ended_at: chrono::DateTime<chrono::Utc>,
        status: impl Into<TrialStatus>,
        subscription: Subscription,
    ) -> Self {
        Self {
            customer,
            end_date,
            ended_at,
            status: status.into(),
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TrialEndedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("end_date")?;
        let field_2 = fields.required("ended_at")?;
        let field_3 = fields.required("status")?;
        let field_4 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            end_date: field_1,
            ended_at: field_2,
            status: field_3,
            subscription: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TrialEndedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("end_date", &self.end_date)?;
        out.put("ended_at", &self.ended_at)?;
        out.put("status", &self.status)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TrialEndedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TrialEndedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
