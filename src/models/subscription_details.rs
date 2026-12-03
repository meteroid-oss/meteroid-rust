// this file is @generated
use super::{
    applied_coupon_detailed::AppliedCouponDetailed, billing_period_enum::BillingPeriodEnum,
    currency::Currency, customer_id::CustomerId, entitlement::Entitlement,
    minimum_commitment::MinimumCommitment, payment_methods_config::PaymentMethodsConfig,
    pending_scheduled_event::PendingScheduledEvent, plan_id::PlanId, plan_option_id::PlanOptionId,
    plan_version_id::PlanVersionId, resource_id::ResourceId,
    subscription_add_on::SubscriptionAddOn, subscription_component::SubscriptionComponent,
    subscription_id::SubscriptionId, subscription_status_enum::SubscriptionStatusEnum,
    usage_filter::UsageFilter,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionDetails {
    /// When the subscription was activated (first payment or activation condition met)
    pub activated_at: Option<chrono::DateTime<chrono::Utc>>,

    pub add_ons: Vec<SubscriptionAddOn>,

    pub applied_coupons: Vec<AppliedCouponDetailed>,

    pub auto_advance_invoices: bool,

    pub billing_day_anchor: i32,

    /// When billing started (after any trial period)
    pub billing_start_date: Option<chrono::NaiveDate>,

    pub charge_automatically: bool,

    pub checkout_url: Option<String>,

    pub components: Vec<SubscriptionComponent>,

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

    pub entitlements: Option<Vec<Entitlement>>,

    pub id: SubscriptionId,

    /// Default memo for invoices
    pub invoice_memo: Option<String>,

    /// With `metric_not_attributed`: the codes of the metrics it prices that are not attributed
    /// to its resource's type, so it bills none of their usage.
    pub metrics_not_attributed: Option<Vec<String>>,

    /// Materialized minimum-commitment floor on this subscription (plan snapshot or operator
    /// override). Read-only here — set it at creation, or change it via a subscription amendment.
    pub minimum_commitment: Option<MinimumCommitment>,

    /// Monthly recurring revenue in cents
    pub mrr_cents: i64,

    /// Payment terms in days (0 = due on issue)
    pub net_terms: i32,

    pub payment_methods_config: Option<PaymentMethodsConfig>,

    /// Changes scheduled to apply later: cancellation, plan change or amendment.
    pub pending_events: Option<Vec<PendingScheduledEvent>>,

    /// Billing period (monthly, annual, etc.)
    pub period: BillingPeriodEnum,

    pub plan_id: PlanId,

    pub plan_name: String,

    /// The plan option it bought; absent for a subscription made before plan options.
    pub plan_option_id: Option<PlanOptionId>,

    pub plan_version: i32,

    pub plan_version_id: PlanVersionId,

    pub purchase_order: Option<String>,

    /// The stored resource it is for: it bills the metrics attributed to that resource's type,
    /// for the events carrying its key value. Absent for the whole customer.
    pub resource_id: Option<ResourceId>,

    /// Date the subscription ends at the start of, when a cancellation is scheduled: its first
    /// day without service. `end_date` is not affected by a scheduled cancellation.
    pub scheduled_cancellation_date: Option<chrono::NaiveDate>,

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

    /// What it is sold with as it stands, worth showing: `plan_sold_for_mismatch` (the plan is
    /// sold for another target), `metric_not_attributed` (its resource never bills some metrics
    /// it prices, listed in `metrics_not_attributed`).
    pub warnings: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionDetails {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<SubscriptionAddOn>,
        applied_coupons: Vec<AppliedCouponDetailed>,
        auto_advance_invoices: bool,
        billing_day_anchor: i32,
        charge_automatically: bool,
        components: Vec<SubscriptionComponent>,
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
            add_ons,
            applied_coupons,
            auto_advance_invoices,
            billing_day_anchor,
            billing_start_date: None,
            charge_automatically,
            checkout_url: None,
            components,
            created_at,
            currency: currency.into(),
            current_period_end: None,
            current_period_start,
            custom_properties,
            customer_alias: None,
            customer_id: customer_id.into(),
            customer_name: customer_name.into(),
            end_date: None,
            entitlements: None,
            id: id.into(),
            invoice_memo: None,
            metrics_not_attributed: None,
            minimum_commitment: None,
            mrr_cents,
            net_terms,
            payment_methods_config: None,
            pending_events: None,
            period: period.into(),
            plan_id: plan_id.into(),
            plan_name: plan_name.into(),
            plan_option_id: None,
            plan_version,
            plan_version_id: plan_version_id.into(),
            purchase_order: None,
            resource_id: None,
            scheduled_cancellation_date: None,
            start_date,
            status: status.into(),
            tax_inclusive,
            trial_duration: None,
            usage_filter: None,
            usage_filter_effective_from: None,
            warnings: None,
            extra: serde_json::Map::new(),
        }
    }
}

#[allow(deprecated)]
impl crate::models::codec::Decode for SubscriptionDetails {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activated_at")?;
        let field_1 = fields.required("add_ons")?;
        let field_2 = fields.required("applied_coupons")?;
        let field_3 = fields.required("auto_advance_invoices")?;
        let field_4 = fields.required("billing_day_anchor")?;
        let field_5 = fields.optional("billing_start_date")?;
        let field_6 = fields.required("charge_automatically")?;
        let field_7 = fields.optional("checkout_url")?;
        let field_8 = fields.required("components")?;
        let field_9 = fields.required("created_at")?;
        let field_10 = fields.required("currency")?;
        let field_11 = fields.optional("current_period_end")?;
        let field_12 = fields.required("current_period_start")?;
        let field_13 = fields.required("custom_properties")?;
        let field_14 = fields.optional("customer_alias")?;
        let field_15 = fields.required("customer_id")?;
        let field_16 = fields.required("customer_name")?;
        let field_17 = fields.optional("end_date")?;
        let field_18 = fields.optional("entitlements")?;
        let field_19 = fields.required("id")?;
        let field_20 = fields.optional("invoice_memo")?;
        let field_21 = fields.optional("metrics_not_attributed")?;
        let field_22 = fields.optional("minimum_commitment")?;
        let field_23 = fields.required("mrr_cents")?;
        let field_24 = fields.required("net_terms")?;
        let field_25 = fields.optional("payment_methods_config")?;
        let field_26 = fields.optional("pending_events")?;
        let field_27 = fields.required("period")?;
        let field_28 = fields.required("plan_id")?;
        let field_29 = fields.required("plan_name")?;
        let field_30 = fields.optional("plan_option_id")?;
        let field_31 = fields.required("plan_version")?;
        let field_32 = fields.required("plan_version_id")?;
        let field_33 = fields.optional("purchase_order")?;
        let field_34 = fields.optional("resource_id")?;
        let field_35 = fields.optional("scheduled_cancellation_date")?;
        let field_36 = fields.required("start_date")?;
        let field_37 = fields.required("status")?;
        let field_38 = fields.required("tax_inclusive")?;
        let field_39 = fields.optional("trial_duration")?;
        let field_40 = fields.optional("usage_filter")?;
        let field_41 = fields.optional("usage_filter_effective_from")?;
        let field_42 = fields.optional("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            activated_at: field_0,
            add_ons: field_1,
            applied_coupons: field_2,
            auto_advance_invoices: field_3,
            billing_day_anchor: field_4,
            billing_start_date: field_5,
            charge_automatically: field_6,
            checkout_url: field_7,
            components: field_8,
            created_at: field_9,
            currency: field_10,
            current_period_end: field_11,
            current_period_start: field_12,
            custom_properties: field_13,
            customer_alias: field_14,
            customer_id: field_15,
            customer_name: field_16,
            end_date: field_17,
            entitlements: field_18,
            id: field_19,
            invoice_memo: field_20,
            metrics_not_attributed: field_21,
            minimum_commitment: field_22,
            mrr_cents: field_23,
            net_terms: field_24,
            payment_methods_config: field_25,
            pending_events: field_26,
            period: field_27,
            plan_id: field_28,
            plan_name: field_29,
            plan_option_id: field_30,
            plan_version: field_31,
            plan_version_id: field_32,
            purchase_order: field_33,
            resource_id: field_34,
            scheduled_cancellation_date: field_35,
            start_date: field_36,
            status: field_37,
            tax_inclusive: field_38,
            trial_duration: field_39,
            usage_filter: field_40,
            usage_filter_effective_from: field_41,
            warnings: field_42,
            extra: rest,
        })
    }
}

#[allow(deprecated)]
impl crate::models::codec::Encode for SubscriptionDetails {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activated_at", &self.activated_at)?;
        out.put("add_ons", &self.add_ons)?;
        out.put("applied_coupons", &self.applied_coupons)?;
        out.put("auto_advance_invoices", &self.auto_advance_invoices)?;
        out.put("billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "billing_start_date", &self.billing_start_date)?;
        out.put("charge_automatically", &self.charge_automatically)?;
        crate::models::codec::put_some(out, "checkout_url", &self.checkout_url)?;
        out.put("components", &self.components)?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "current_period_end", &self.current_period_end)?;
        out.put("current_period_start", &self.current_period_start)?;
        out.put("custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "customer_alias", &self.customer_alias)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("customer_name", &self.customer_name)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "invoice_memo", &self.invoice_memo)?;
        crate::models::codec::put_some(
            out,
            "metrics_not_attributed",
            &self.metrics_not_attributed,
        )?;
        crate::models::codec::put_some(out, "minimum_commitment", &self.minimum_commitment)?;
        out.put("mrr_cents", &self.mrr_cents)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(
            out,
            "payment_methods_config",
            &self.payment_methods_config,
        )?;
        crate::models::codec::put_some(out, "pending_events", &self.pending_events)?;
        out.put("period", &self.period)?;
        out.put("plan_id", &self.plan_id)?;
        out.put("plan_name", &self.plan_name)?;
        crate::models::codec::put_some(out, "plan_option_id", &self.plan_option_id)?;
        out.put("plan_version", &self.plan_version)?;
        out.put("plan_version_id", &self.plan_version_id)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        crate::models::codec::put_some(
            out,
            "scheduled_cancellation_date",
            &self.scheduled_cancellation_date,
        )?;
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
        crate::models::codec::put_some(out, "warnings", &self.warnings)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionDetails {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionDetails {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
