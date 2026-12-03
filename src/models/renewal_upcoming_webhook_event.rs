// this file is @generated
use super::{
    customer_id::CustomerId, event_id::EventId, event_type::EventType, renewal_mode::RenewalMode,
    renewal_source::RenewalSource, subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RenewalUpcomingWebhookEvent {
    /// The term's renewal, for a subscription under a contract term.
    pub auto_renew: Option<bool>,

    pub currency: String,

    pub customer_id: CustomerId,

    /// The checkpoint reached: how many days before the opt-out deadline, else the date.
    pub days_before: i32,

    pub mode: RenewalMode,

    pub mrr_cents: i64,

    pub notice_days: Option<i32>,

    /// The last day the renewal can be opted out of, for a term renewing with notice.
    pub opt_out_deadline: Option<chrono::NaiveDate>,

    pub plan_name: String,

    /// The day the subscription renews, ends or cancels.
    pub renewal_date: chrono::NaiveDate,

    pub renewal_months: Option<i32>,

    pub source: RenewalSource,

    pub subscription_id: SubscriptionId,

    /// Percent added at the renewal to each fee priced by one amount, as a decimal string.
    pub uplift_percent: Option<String>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RenewalUpcomingWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        days_before: i32,
        mode: impl Into<RenewalMode>,
        mrr_cents: i64,
        plan_name: impl Into<String>,
        renewal_date: chrono::NaiveDate,
        source: impl Into<RenewalSource>,
        subscription_id: impl Into<SubscriptionId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            auto_renew: None,
            currency: currency.into(),
            customer_id: customer_id.into(),
            days_before,
            mode: mode.into(),
            mrr_cents,
            notice_days: None,
            opt_out_deadline: None,
            plan_name: plan_name.into(),
            renewal_date,
            renewal_months: None,
            source: source.into(),
            subscription_id: subscription_id.into(),
            uplift_percent: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RenewalUpcomingWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("auto_renew")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("customer_id")?;
        let field_3 = fields.required("days_before")?;
        let field_4 = fields.required("mode")?;
        let field_5 = fields.required("mrr_cents")?;
        let field_6 = fields.optional("notice_days")?;
        let field_7 = fields.optional("opt_out_deadline")?;
        let field_8 = fields.required("plan_name")?;
        let field_9 = fields.required("renewal_date")?;
        let field_10 = fields.optional("renewal_months")?;
        let field_11 = fields.required("source")?;
        let field_12 = fields.required("subscription_id")?;
        let field_13 = fields.optional("uplift_percent")?;
        let field_14 = fields.required("id")?;
        let field_15 = fields.required("timestamp")?;
        let field_16 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_renew: field_0,
            currency: field_1,
            customer_id: field_2,
            days_before: field_3,
            mode: field_4,
            mrr_cents: field_5,
            notice_days: field_6,
            opt_out_deadline: field_7,
            plan_name: field_8,
            renewal_date: field_9,
            renewal_months: field_10,
            source: field_11,
            subscription_id: field_12,
            uplift_percent: field_13,
            id: field_14,
            timestamp: field_15,
            r#type: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RenewalUpcomingWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "auto_renew", &self.auto_renew)?;
        out.put("currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("days_before", &self.days_before)?;
        out.put("mode", &self.mode)?;
        out.put("mrr_cents", &self.mrr_cents)?;
        crate::models::codec::put_some(out, "notice_days", &self.notice_days)?;
        crate::models::codec::put_some(out, "opt_out_deadline", &self.opt_out_deadline)?;
        out.put("plan_name", &self.plan_name)?;
        out.put("renewal_date", &self.renewal_date)?;
        crate::models::codec::put_some(out, "renewal_months", &self.renewal_months)?;
        out.put("source", &self.source)?;
        out.put("subscription_id", &self.subscription_id)?;
        crate::models::codec::put_some(out, "uplift_percent", &self.uplift_percent)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RenewalUpcomingWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RenewalUpcomingWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
