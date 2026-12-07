// this file is @generated
use super::{
    customer_ref::CustomerRef, money::Money, renewal_mode::RenewalMode,
    renewal_source::RenewalSource, renewal_term::RenewalTerm, subscription::Subscription,
};

/// A subscription reached a notice checkpoint before it renews, its term ends or it cancels
/// (`subscription.renewal_upcoming`, R-157).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RenewalUpcomingEventData {
    pub customer: CustomerRef,

    /// The checkpoint reached: how many days before the opt-out deadline, else the date.
    pub days_before: i32,

    pub mode: RenewalMode,

    /// The subscription's monthly recurring revenue when the notice was made, tax excluded.
    pub mrr: Money,

    pub notified_at: chrono::DateTime<chrono::Utc>,

    /// The last day the renewal can be opted out of, for a term renewing with notice.
    pub opt_out_deadline: Option<chrono::NaiveDate>,

    /// The day the subscription renews, ends or cancels.
    pub renewal_date: chrono::NaiveDate,

    pub source: RenewalSource,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// The contract term, for a subscription under one.
    pub term: Option<RenewalTerm>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RenewalUpcomingEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        days_before: i32,
        mode: impl Into<RenewalMode>,
        mrr: Money,
        notified_at: chrono::DateTime<chrono::Utc>,
        renewal_date: chrono::NaiveDate,
        source: impl Into<RenewalSource>,
        subscription: Subscription,
    ) -> Self {
        Self {
            customer,
            days_before,
            mode: mode.into(),
            mrr,
            notified_at,
            opt_out_deadline: None,
            renewal_date,
            source: source.into(),
            subscription,
            term: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RenewalUpcomingEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("days_before")?;
        let field_2 = fields.required("mode")?;
        let field_3 = fields.required("mrr")?;
        let field_4 = fields.required("notified_at")?;
        let field_5 = fields.optional("opt_out_deadline")?;
        let field_6 = fields.required("renewal_date")?;
        let field_7 = fields.required("source")?;
        let field_8 = fields.required("subscription")?;
        let field_9 = fields.optional("term")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            days_before: field_1,
            mode: field_2,
            mrr: field_3,
            notified_at: field_4,
            opt_out_deadline: field_5,
            renewal_date: field_6,
            source: field_7,
            subscription: field_8,
            term: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RenewalUpcomingEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("days_before", &self.days_before)?;
        out.put("mode", &self.mode)?;
        out.put("mrr", &self.mrr)?;
        out.put("notified_at", &self.notified_at)?;
        crate::models::codec::put_some(out, "opt_out_deadline", &self.opt_out_deadline)?;
        out.put("renewal_date", &self.renewal_date)?;
        out.put("source", &self.source)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "term", &self.term)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RenewalUpcomingEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RenewalUpcomingEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
