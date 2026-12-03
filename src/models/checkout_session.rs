// this file is @generated
use super::{
    checkout_session_id::CheckoutSessionId, checkout_session_status::CheckoutSessionStatus,
    checkout_type::CheckoutType, customer_id::CustomerId,
    payment_methods_config::PaymentMethodsConfig, plan_version_id::PlanVersionId,
    subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckoutSession {
    pub billing_day_anchor: Option<i32>,

    pub billing_start_date: Option<chrono::NaiveDate>,

    pub cancel_url: Option<String>,

    pub checkout_type: CheckoutType,

    pub checkout_url: Option<String>,

    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub coupon_code: Option<String>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub customer_id: CustomerId,

    /// When the session expires. None means the session never expires.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: CheckoutSessionId,

    /// With `metric_not_attributed`: the codes of the metrics it prices that are not attributed
    /// to its resource's type, so its subscription would bill none of their usage.
    pub metrics_not_attributed: Option<Vec<String>>,

    pub net_terms: Option<i32>,

    /// The alias of the plan option bought.
    pub option: Option<String>,

    pub payment_methods_config: Option<PaymentMethodsConfig>,

    pub plan_version_id: PlanVersionId,

    /// The stored resource the subscription is for; absent for the customer.
    pub resource_id: Option<String>,

    pub status: CheckoutSessionStatus,

    pub subscription_id: Option<SubscriptionId>,

    pub success_url: Option<String>,

    pub trial_duration_days: Option<i32>,

    /// On creation, what its subscription would be accepted with: `plan_sold_for_mismatch` (the
    /// plan is sold for another target), `metric_not_attributed` (its resource would never bill
    /// some metrics it prices, listed in `metrics_not_attributed`).
    pub warnings: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckoutSession {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        checkout_type: impl Into<CheckoutType>,
        created_at: chrono::DateTime<chrono::Utc>,
        customer_id: impl Into<CustomerId>,
        id: impl Into<CheckoutSessionId>,
        plan_version_id: impl Into<PlanVersionId>,
        status: impl Into<CheckoutSessionStatus>,
    ) -> Self {
        Self {
            billing_day_anchor: None,
            billing_start_date: None,
            cancel_url: None,
            checkout_type: checkout_type.into(),
            checkout_url: None,
            completed_at: None,
            coupon_code: None,
            created_at,
            customer_id: customer_id.into(),
            expires_at: None,
            id: id.into(),
            metrics_not_attributed: None,
            net_terms: None,
            option: None,
            payment_methods_config: None,
            plan_version_id: plan_version_id.into(),
            resource_id: None,
            status: status.into(),
            subscription_id: None,
            success_url: None,
            trial_duration_days: None,
            warnings: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CheckoutSession {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("billing_day_anchor")?;
        let field_1 = fields.optional("billing_start_date")?;
        let field_2 = fields.optional("cancel_url")?;
        let field_3 = fields.required("checkout_type")?;
        let field_4 = fields.optional("checkout_url")?;
        let field_5 = fields.optional("completed_at")?;
        let field_6 = fields.optional("coupon_code")?;
        let field_7 = fields.required("created_at")?;
        let field_8 = fields.required("customer_id")?;
        let field_9 = fields.optional("expires_at")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.optional("metrics_not_attributed")?;
        let field_12 = fields.optional("net_terms")?;
        let field_13 = fields.optional("option")?;
        let field_14 = fields.optional("payment_methods_config")?;
        let field_15 = fields.required("plan_version_id")?;
        let field_16 = fields.optional("resource_id")?;
        let field_17 = fields.required("status")?;
        let field_18 = fields.optional("subscription_id")?;
        let field_19 = fields.optional("success_url")?;
        let field_20 = fields.optional("trial_duration_days")?;
        let field_21 = fields.optional("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_day_anchor: field_0,
            billing_start_date: field_1,
            cancel_url: field_2,
            checkout_type: field_3,
            checkout_url: field_4,
            completed_at: field_5,
            coupon_code: field_6,
            created_at: field_7,
            customer_id: field_8,
            expires_at: field_9,
            id: field_10,
            metrics_not_attributed: field_11,
            net_terms: field_12,
            option: field_13,
            payment_methods_config: field_14,
            plan_version_id: field_15,
            resource_id: field_16,
            status: field_17,
            subscription_id: field_18,
            success_url: field_19,
            trial_duration_days: field_20,
            warnings: field_21,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CheckoutSession {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "billing_start_date", &self.billing_start_date)?;
        crate::models::codec::put_some(out, "cancel_url", &self.cancel_url)?;
        out.put("checkout_type", &self.checkout_type)?;
        crate::models::codec::put_some(out, "checkout_url", &self.checkout_url)?;
        crate::models::codec::put_some(out, "completed_at", &self.completed_at)?;
        crate::models::codec::put_some(out, "coupon_code", &self.coupon_code)?;
        out.put("created_at", &self.created_at)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(
            out,
            "metrics_not_attributed",
            &self.metrics_not_attributed,
        )?;
        crate::models::codec::put_some(out, "net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(
            out,
            "payment_methods_config",
            &self.payment_methods_config,
        )?;
        out.put("plan_version_id", &self.plan_version_id)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        crate::models::codec::put_some(out, "success_url", &self.success_url)?;
        crate::models::codec::put_some(out, "trial_duration_days", &self.trial_duration_days)?;
        crate::models::codec::put_some(out, "warnings", &self.warnings)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CheckoutSession {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CheckoutSession {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
