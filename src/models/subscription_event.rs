// this file is @generated
use super::{
    billing_period_enum::BillingPeriodEnum, customer_id::CustomerId, event_id::EventId,
    event_type::EventType, subscription_id::SubscriptionId,
    subscription_origin::SubscriptionOrigin, subscription_status_enum::SubscriptionStatusEnum,
    subscription_update_type::SubscriptionUpdateType,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionEvent {
    pub activated_at: Option<chrono::DateTime<chrono::Utc>>,

    pub auto_advance_invoices: bool,

    pub billing_day_anchor: i32,

    pub billing_start_date: Option<chrono::NaiveDate>,

    /// Present on `subscription.cancelled` when a reason was supplied.
    pub cancellation_reason: Option<String>,

    /// Present on `subscription.updated`: which mutation fired the event.
    pub change_type: Option<SubscriptionUpdateType>,

    pub charge_automatically: bool,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub currency: String,

    /// User-defined custom property values, keyed by definition key.
    pub custom_properties: serde_json::Value,

    pub customer_alias: Option<String>,

    pub customer_id: CustomerId,

    pub customer_name: String,

    pub end_date: Option<chrono::NaiveDate>,

    pub invoice_memo: Option<String>,

    pub invoice_threshold: Option<String>,

    pub mrr_cents: i64,

    pub net_terms: i32,

    /// Present on `subscription.created` when no request for this subscription alone created it.
    pub origin: Option<SubscriptionOrigin>,

    pub period: BillingPeriodEnum,

    pub plan_name: String,

    pub purchase_order: Option<String>,

    pub start_date: chrono::NaiveDate,

    pub status: SubscriptionStatusEnum,

    pub subscription_id: SubscriptionId,

    pub trial_duration: Option<i32>,

    pub version: i32,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        auto_advance_invoices: bool,
        billing_day_anchor: i32,
        charge_automatically: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        custom_properties: serde_json::Value,
        customer_id: impl Into<CustomerId>,
        customer_name: impl Into<String>,
        mrr_cents: i64,
        net_terms: i32,
        period: impl Into<BillingPeriodEnum>,
        plan_name: impl Into<String>,
        start_date: chrono::NaiveDate,
        status: impl Into<SubscriptionStatusEnum>,
        subscription_id: impl Into<SubscriptionId>,
        version: i32,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            activated_at: None,
            auto_advance_invoices,
            billing_day_anchor,
            billing_start_date: None,
            cancellation_reason: None,
            change_type: None,
            charge_automatically,
            created_at,
            currency: currency.into(),
            custom_properties,
            customer_alias: None,
            customer_id: customer_id.into(),
            customer_name: customer_name.into(),
            end_date: None,
            invoice_memo: None,
            invoice_threshold: None,
            mrr_cents,
            net_terms,
            origin: None,
            period: period.into(),
            plan_name: plan_name.into(),
            purchase_order: None,
            start_date,
            status: status.into(),
            subscription_id: subscription_id.into(),
            trial_duration: None,
            version,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activated_at")?;
        let field_1 = fields.required("auto_advance_invoices")?;
        let field_2 = fields.required("billing_day_anchor")?;
        let field_3 = fields.optional("billing_start_date")?;
        let field_4 = fields.optional("cancellation_reason")?;
        let field_5 = fields.optional("change_type")?;
        let field_6 = fields.required("charge_automatically")?;
        let field_7 = fields.required("created_at")?;
        let field_8 = fields.required("currency")?;
        let field_9 = fields.required("custom_properties")?;
        let field_10 = fields.optional("customer_alias")?;
        let field_11 = fields.required("customer_id")?;
        let field_12 = fields.required("customer_name")?;
        let field_13 = fields.optional("end_date")?;
        let field_14 = fields.optional("invoice_memo")?;
        let field_15 = fields.optional("invoice_threshold")?;
        let field_16 = fields.required("mrr_cents")?;
        let field_17 = fields.required("net_terms")?;
        let field_18 = fields.optional("origin")?;
        let field_19 = fields.required("period")?;
        let field_20 = fields.required("plan_name")?;
        let field_21 = fields.optional("purchase_order")?;
        let field_22 = fields.required("start_date")?;
        let field_23 = fields.required("status")?;
        let field_24 = fields.required("subscription_id")?;
        let field_25 = fields.optional("trial_duration")?;
        let field_26 = fields.required("version")?;
        let field_27 = fields.required("id")?;
        let field_28 = fields.required("timestamp")?;
        let field_29 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            activated_at: field_0,
            auto_advance_invoices: field_1,
            billing_day_anchor: field_2,
            billing_start_date: field_3,
            cancellation_reason: field_4,
            change_type: field_5,
            charge_automatically: field_6,
            created_at: field_7,
            currency: field_8,
            custom_properties: field_9,
            customer_alias: field_10,
            customer_id: field_11,
            customer_name: field_12,
            end_date: field_13,
            invoice_memo: field_14,
            invoice_threshold: field_15,
            mrr_cents: field_16,
            net_terms: field_17,
            origin: field_18,
            period: field_19,
            plan_name: field_20,
            purchase_order: field_21,
            start_date: field_22,
            status: field_23,
            subscription_id: field_24,
            trial_duration: field_25,
            version: field_26,
            id: field_27,
            timestamp: field_28,
            r#type: field_29,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activated_at", &self.activated_at)?;
        out.put("auto_advance_invoices", &self.auto_advance_invoices)?;
        out.put("billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "billing_start_date", &self.billing_start_date)?;
        crate::models::codec::put_some(out, "cancellation_reason", &self.cancellation_reason)?;
        crate::models::codec::put_some(out, "change_type", &self.change_type)?;
        out.put("charge_automatically", &self.charge_automatically)?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "customer_alias", &self.customer_alias)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("customer_name", &self.customer_name)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "invoice_memo", &self.invoice_memo)?;
        crate::models::codec::put_some(out, "invoice_threshold", &self.invoice_threshold)?;
        out.put("mrr_cents", &self.mrr_cents)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "origin", &self.origin)?;
        out.put("period", &self.period)?;
        out.put("plan_name", &self.plan_name)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        out.put("start_date", &self.start_date)?;
        out.put("status", &self.status)?;
        out.put("subscription_id", &self.subscription_id)?;
        crate::models::codec::put_some(out, "trial_duration", &self.trial_duration)?;
        out.put("version", &self.version)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
