// this file is @generated
use super::{
    customer_id::CustomerId, event_id::EventId, event_type::EventType,
    price_change_line::PriceChangeLine, rollout_id::RolloutId, subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PriceChangeWebhookEvent {
    /// The same after the change.
    pub after_amount: Option<i64>,

    /// A billing period's recurring amount before the change, in minor units, coupons taken off
    /// and usage aside; absent when the date is past what can be projected.
    pub before_amount: Option<i64>,

    pub currency: String,

    pub customer_id: CustomerId,

    /// When the whole change is in force: a renewal, or a contract's term end.
    pub effective_date: chrono::NaiveDate,

    /// The same at a ramp's first step.
    pub first_step_amount: Option<i64>,

    pub lines: Vec<PriceChangeLine>,

    pub occurred_at: chrono::DateTime<chrono::Utc>,

    /// Months in the billing period the amounts are of.
    pub period_months: i32,

    /// A ramp's first step, half of each price change, before `effective_date`.
    pub ramp_from: Option<chrono::NaiveDate>,

    pub rollout_id: RolloutId,

    pub subscription_id: SubscriptionId,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceChangeWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        effective_date: chrono::NaiveDate,
        lines: Vec<PriceChangeLine>,
        occurred_at: chrono::DateTime<chrono::Utc>,
        period_months: i32,
        rollout_id: impl Into<RolloutId>,
        subscription_id: impl Into<SubscriptionId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            after_amount: None,
            before_amount: None,
            currency: currency.into(),
            customer_id: customer_id.into(),
            effective_date,
            first_step_amount: None,
            lines,
            occurred_at,
            period_months,
            ramp_from: None,
            rollout_id: rollout_id.into(),
            subscription_id: subscription_id.into(),
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PriceChangeWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("after_amount")?;
        let field_1 = fields.optional("before_amount")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("customer_id")?;
        let field_4 = fields.required("effective_date")?;
        let field_5 = fields.optional("first_step_amount")?;
        let field_6 = fields.required("lines")?;
        let field_7 = fields.required("occurred_at")?;
        let field_8 = fields.required("period_months")?;
        let field_9 = fields.optional("ramp_from")?;
        let field_10 = fields.required("rollout_id")?;
        let field_11 = fields.required("subscription_id")?;
        let field_12 = fields.required("id")?;
        let field_13 = fields.required("timestamp")?;
        let field_14 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            after_amount: field_0,
            before_amount: field_1,
            currency: field_2,
            customer_id: field_3,
            effective_date: field_4,
            first_step_amount: field_5,
            lines: field_6,
            occurred_at: field_7,
            period_months: field_8,
            ramp_from: field_9,
            rollout_id: field_10,
            subscription_id: field_11,
            id: field_12,
            timestamp: field_13,
            r#type: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceChangeWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "after_amount", &self.after_amount)?;
        crate::models::codec::put_some(out, "before_amount", &self.before_amount)?;
        out.put("currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("effective_date", &self.effective_date)?;
        crate::models::codec::put_some(out, "first_step_amount", &self.first_step_amount)?;
        out.put("lines", &self.lines)?;
        out.put("occurred_at", &self.occurred_at)?;
        out.put("period_months", &self.period_months)?;
        crate::models::codec::put_some(out, "ramp_from", &self.ramp_from)?;
        out.put("rollout_id", &self.rollout_id)?;
        out.put("subscription_id", &self.subscription_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceChangeWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceChangeWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
