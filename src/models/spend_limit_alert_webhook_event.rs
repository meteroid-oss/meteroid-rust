// this file is @generated
use super::{
    customer_id::CustomerId, event_id::EventId, event_type::EventType,
    spend_limit_id::SpendLimitId, webhook_out_spend_limit_action::WebhookOutSpendLimitAction,
    webhook_out_spend_limit_set_by::WebhookOutSpendLimitSetBy,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpendLimitAlertWebhookEvent {
    pub action: WebhookOutSpendLimitAction,

    /// The limit, in minor units of its currency.
    pub amount: i64,

    pub as_of: chrono::DateTime<chrono::Utc>,

    /// ISO 4217 code of the limit's currency.
    pub currency: String,

    pub customer_alias: Option<String>,

    pub customer_id: CustomerId,

    /// Always false: spend is computed from usage aggregated asynchronously.
    pub exact: bool,

    /// When the earliest current billing period ends, resetting part or all of the spend.
    pub resets_at: Option<chrono::NaiveDate>,

    pub set_by: WebhookOutSpendLimitSetBy,

    pub spend_limit_id: SpendLimitId,

    /// Percentage of the limit the notification is for; 100 is the limit itself, and on
    /// `spend_limit.cleared` the limit the spend fell back under.
    pub threshold_pct: i32,

    /// Usage charges of the current billing periods, in minor units, including usage not
    /// invoiced yet.
    pub used: i64,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SpendLimitAlertWebhookEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        action: impl Into<WebhookOutSpendLimitAction>,
        amount: i64,
        as_of: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        exact: bool,
        set_by: impl Into<WebhookOutSpendLimitSetBy>,
        spend_limit_id: impl Into<SpendLimitId>,
        threshold_pct: i32,
        used: i64,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            action: action.into(),
            amount,
            as_of,
            currency: currency.into(),
            customer_alias: None,
            customer_id: customer_id.into(),
            exact,
            resets_at: None,
            set_by: set_by.into(),
            spend_limit_id: spend_limit_id.into(),
            threshold_pct,
            used,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SpendLimitAlertWebhookEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("action")?;
        let field_1 = fields.required("amount")?;
        let field_2 = fields.required("as_of")?;
        let field_3 = fields.required("currency")?;
        let field_4 = fields.optional("customer_alias")?;
        let field_5 = fields.required("customer_id")?;
        let field_6 = fields.required("exact")?;
        let field_7 = fields.optional("resets_at")?;
        let field_8 = fields.required("set_by")?;
        let field_9 = fields.required("spend_limit_id")?;
        let field_10 = fields.required("threshold_pct")?;
        let field_11 = fields.required("used")?;
        let field_12 = fields.required("id")?;
        let field_13 = fields.required("timestamp")?;
        let field_14 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            action: field_0,
            amount: field_1,
            as_of: field_2,
            currency: field_3,
            customer_alias: field_4,
            customer_id: field_5,
            exact: field_6,
            resets_at: field_7,
            set_by: field_8,
            spend_limit_id: field_9,
            threshold_pct: field_10,
            used: field_11,
            id: field_12,
            timestamp: field_13,
            r#type: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SpendLimitAlertWebhookEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("action", &self.action)?;
        out.put("amount", &self.amount)?;
        out.put("as_of", &self.as_of)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "customer_alias", &self.customer_alias)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("exact", &self.exact)?;
        crate::models::codec::put_some(out, "resets_at", &self.resets_at)?;
        out.put("set_by", &self.set_by)?;
        out.put("spend_limit_id", &self.spend_limit_id)?;
        out.put("threshold_pct", &self.threshold_pct)?;
        out.put("used", &self.used)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SpendLimitAlertWebhookEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SpendLimitAlertWebhookEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
