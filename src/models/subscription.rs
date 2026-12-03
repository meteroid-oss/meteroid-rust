// this file is @generated
use super::{
    billing_period_enum::BillingPeriodEnum, currency::Currency, customer_id::CustomerId,
    payment_methods_config::PaymentMethodsConfig, plan_id::PlanId, plan_option_id::PlanOptionId,
    plan_version_id::PlanVersionId, resource_id::ResourceId, subscription_id::SubscriptionId,
    subscription_status_enum::SubscriptionStatusEnum, usage_filter::UsageFilter,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Subscription {
    /// When the subscription was activated (first payment or activation condition met)
    pub activated_at: Option<chrono::DateTime<chrono::Utc>>,

    /// If false, invoices will stay in Draft until manually reviewed and finalized. Default to true.
    pub auto_advance_invoices: bool,

    pub billing_day_anchor: i32,

    /// When billing started (after any trial period)
    pub billing_start_date: Option<chrono::NaiveDate>,

    /// Automatically try to charge the customer's configured payment method on finalize.
    pub charge_automatically: bool,

    /// When the subscription was created
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub currency: Currency,

    /// Current billing period end date
    pub current_period_end: Option<chrono::NaiveDate>,

    /// Current billing period start date
    pub current_period_start: chrono::NaiveDate,

    /// User-defined custom property values, keyed by definition `key`.
    pub custom_properties: serde_json::Value,

    pub customer_alias: Option<String>,

    pub customer_id: CustomerId,

    pub customer_name: String,

    /// When the subscription ends (if set)
    pub end_date: Option<chrono::NaiveDate>,

    pub id: SubscriptionId,

    /// Default memo for invoices
    pub invoice_memo: Option<String>,

    /// Monthly recurring revenue in cents
    pub mrr_cents: i64,

    /// Payment terms in days (0 = due on issue)
    pub net_terms: i32,

    /// Payment methods configuration (Online, BankTransfer, or External)
    pub payment_methods_config: Option<PaymentMethodsConfig>,

    /// Billing period (monthly, annual, etc.)
    pub period: BillingPeriodEnum,

    pub plan_description: Option<String>,

    pub plan_id: PlanId,

    pub plan_name: String,

    /// The plan option it bought; absent for a subscription made before plan options.
    pub plan_option_id: Option<PlanOptionId>,

    pub plan_version: i32,

    pub plan_version_id: PlanVersionId,

    pub purchase_order: Option<String>,

    /// The stored resource it is for, fixed once active; absent for the whole customer.
    pub resource_id: Option<ResourceId>,

    /// When the subscription contract starts (benefits apply from this date)
    pub start_date: chrono::NaiveDate,

    pub status: SubscriptionStatusEnum,

    /// The subscription's prices are quoted tax-included (snapshotted from its plan version).
    pub tax_inclusive: bool,

    /// Trial duration in days
    pub trial_duration: Option<i32>,

    /// Deprecated, use `resource_id`: the resource as a filter, when its type has a single key
    /// (the key as `property`, its key value as `value`).
    pub usage_filter: Option<UsageFilter>,

    /// Deprecated: with `usage_filter`, the start date.
    #[deprecated]
    pub usage_filter_effective_from: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Subscription {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        auto_advance_invoices: bool,
        billing_day_anchor: i32,
        charge_automatically: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<Currency>,
        current_period_start: chrono::NaiveDate,
        custom_properties: serde_json::Value,
        customer_id: impl Into<CustomerId>,
        customer_name: impl Into<String>,
        id: impl Into<SubscriptionId>,
        mrr_cents: i64,
        net_terms: i32,
        period: impl Into<BillingPeriodEnum>,
        plan_id: impl Into<PlanId>,
        plan_name: impl Into<String>,
        plan_version: i32,
        plan_version_id: impl Into<PlanVersionId>,
        start_date: chrono::NaiveDate,
        status: impl Into<SubscriptionStatusEnum>,
        tax_inclusive: bool,
    ) -> Self {
        #[allow(deprecated)]
        Self {
            activated_at: None,
            auto_advance_invoices,
            billing_day_anchor,
            billing_start_date: None,
            charge_automatically,
            created_at,
            currency: currency.into(),
            current_period_end: None,
            current_period_start,
            custom_properties,
            customer_alias: None,
            customer_id: customer_id.into(),
            customer_name: customer_name.into(),
            end_date: None,
            id: id.into(),
            invoice_memo: None,
            mrr_cents,
            net_terms,
            payment_methods_config: None,
            period: period.into(),
            plan_description: None,
            plan_id: plan_id.into(),
            plan_name: plan_name.into(),
            plan_option_id: None,
            plan_version,
            plan_version_id: plan_version_id.into(),
            purchase_order: None,
            resource_id: None,
            start_date,
            status: status.into(),
            tax_inclusive,
            trial_duration: None,
            usage_filter: None,
            usage_filter_effective_from: None,
            extra: serde_json::Map::new(),
        }
    }
}

#[allow(deprecated)]
impl crate::models::codec::Decode for Subscription {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activated_at")?;
        let field_1 = fields.required("auto_advance_invoices")?;
        let field_2 = fields.required("billing_day_anchor")?;
        let field_3 = fields.optional("billing_start_date")?;
        let field_4 = fields.required("charge_automatically")?;
        let field_5 = fields.required("created_at")?;
        let field_6 = fields.required("currency")?;
        let field_7 = fields.optional("current_period_end")?;
        let field_8 = fields.required("current_period_start")?;
        let field_9 = fields.required("custom_properties")?;
        let field_10 = fields.optional("customer_alias")?;
        let field_11 = fields.required("customer_id")?;
        let field_12 = fields.required("customer_name")?;
        let field_13 = fields.optional("end_date")?;
        let field_14 = fields.required("id")?;
        let field_15 = fields.optional("invoice_memo")?;
        let field_16 = fields.required("mrr_cents")?;
        let field_17 = fields.required("net_terms")?;
        let field_18 = fields.optional("payment_methods_config")?;
        let field_19 = fields.required("period")?;
        let field_20 = fields.optional("plan_description")?;
        let field_21 = fields.required("plan_id")?;
        let field_22 = fields.required("plan_name")?;
        let field_23 = fields.optional("plan_option_id")?;
        let field_24 = fields.required("plan_version")?;
        let field_25 = fields.required("plan_version_id")?;
        let field_26 = fields.optional("purchase_order")?;
        let field_27 = fields.optional("resource_id")?;
        let field_28 = fields.required("start_date")?;
        let field_29 = fields.required("status")?;
        let field_30 = fields.required("tax_inclusive")?;
        let field_31 = fields.optional("trial_duration")?;
        let field_32 = fields.optional("usage_filter")?;
        let field_33 = fields.optional("usage_filter_effective_from")?;
        let rest = fields.rest()?;
        Ok(Self {
            activated_at: field_0,
            auto_advance_invoices: field_1,
            billing_day_anchor: field_2,
            billing_start_date: field_3,
            charge_automatically: field_4,
            created_at: field_5,
            currency: field_6,
            current_period_end: field_7,
            current_period_start: field_8,
            custom_properties: field_9,
            customer_alias: field_10,
            customer_id: field_11,
            customer_name: field_12,
            end_date: field_13,
            id: field_14,
            invoice_memo: field_15,
            mrr_cents: field_16,
            net_terms: field_17,
            payment_methods_config: field_18,
            period: field_19,
            plan_description: field_20,
            plan_id: field_21,
            plan_name: field_22,
            plan_option_id: field_23,
            plan_version: field_24,
            plan_version_id: field_25,
            purchase_order: field_26,
            resource_id: field_27,
            start_date: field_28,
            status: field_29,
            tax_inclusive: field_30,
            trial_duration: field_31,
            usage_filter: field_32,
            usage_filter_effective_from: field_33,
            extra: rest,
        })
    }
}

#[allow(deprecated)]
impl crate::models::codec::Encode for Subscription {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activated_at", &self.activated_at)?;
        out.put("auto_advance_invoices", &self.auto_advance_invoices)?;
        out.put("billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "billing_start_date", &self.billing_start_date)?;
        out.put("charge_automatically", &self.charge_automatically)?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "current_period_end", &self.current_period_end)?;
        out.put("current_period_start", &self.current_period_start)?;
        out.put("custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "customer_alias", &self.customer_alias)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("customer_name", &self.customer_name)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "invoice_memo", &self.invoice_memo)?;
        out.put("mrr_cents", &self.mrr_cents)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(
            out,
            "payment_methods_config",
            &self.payment_methods_config,
        )?;
        out.put("period", &self.period)?;
        crate::models::codec::put_some(out, "plan_description", &self.plan_description)?;
        out.put("plan_id", &self.plan_id)?;
        out.put("plan_name", &self.plan_name)?;
        crate::models::codec::put_some(out, "plan_option_id", &self.plan_option_id)?;
        out.put("plan_version", &self.plan_version)?;
        out.put("plan_version_id", &self.plan_version_id)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        out.put("start_date", &self.start_date)?;
        out.put("status", &self.status)?;
        out.put("tax_inclusive", &self.tax_inclusive)?;
        crate::models::codec::put_some(out, "trial_duration", &self.trial_duration)?;
        crate::models::codec::put_some(out, "usage_filter", &self.usage_filter)?;
        crate::models::codec::put_some(
            out,
            "usage_filter_effective_from",
            &self.usage_filter_effective_from,
        )?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Subscription {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Subscription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
