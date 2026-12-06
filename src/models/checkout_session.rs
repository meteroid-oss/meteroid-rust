// this file is @generated
use super::{
    after_trial::AfterTrial, checkout_add_on::CheckoutAddOn, checkout_invoicing::CheckoutInvoicing,
    checkout_kind::CheckoutKind, checkout_session_id::CheckoutSessionId,
    checkout_status::CheckoutStatus, coupon_ref::CouponRef, customer_ref::CustomerRef,
    plan_ref::PlanRef, resource_ref::ResourceRef, subscription_offer_input::SubscriptionOfferInput,
    subscription_ref::SubscriptionRef, subscription_trial_input::SubscriptionTrialInput,
};

/// A hosted checkout: the customer pays on `url`, which creates (or changes) the subscription.
/// The quantities, levels and charges asked are the page's and the subscription's, not read back
/// here; a list item carries no `url` (read it on the session).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckoutSession {
    /// The add-ons bought with it.
    pub add_ons: Vec<CheckoutAddOn>,

    /// What the subscription bills each period once its trial ends; read on a single session
    /// with a trial.
    pub after_trial: Option<AfterTrial>,

    /// The day of the month periods start on; the start date's when absent.
    pub billing_day_anchor: Option<i32>,

    /// Where the customer may leave to without paying.
    pub cancel_url: Option<String>,

    /// When it was paid.
    pub completed_at: Option<chrono::DateTime<chrono::Utc>>,

    /// A coupon deleted since the session was created is left out.
    pub coupons: Vec<CouponRef>,

    /// When it was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The customer checking out.
    pub customer: CustomerRef,

    /// The day the subscription stops renewing; it renews until cancelled when absent.
    pub end_date: Option<chrono::NaiveDate>,

    /// Absent: it never expires.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The session's id.
    pub id: CheckoutSessionId,

    /// The invoicing terms of the subscription it creates.
    pub invoicing: CheckoutInvoicing,

    /// The integrator's own key-value data, as sent.
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,

    /// With `metric_not_attributed`: the codes of the metrics it prices that are not attributed
    /// to its resource's type, so its subscription would bill none of their usage.
    pub metrics_not_attributed: Option<Vec<String>>,

    /// What the subscription it creates is given beside its plan, as asked; absent when left out
    /// (the plan's start offer, nothing when the customer already had it).
    pub offer: Option<SubscriptionOfferInput>,

    /// The plan bought, with its version and option.
    pub plan: PlanRef,

    /// The resource the subscription is for; none: the whole customer.
    pub resource: Option<ResourceRef>,

    /// When billing starts; the day it is paid when absent.
    pub start_date: Option<chrono::NaiveDate>,

    /// Where it stands.
    pub status: CheckoutStatus,

    /// The subscription created (or changed) by the checkout.
    pub subscription: Option<SubscriptionRef>,

    /// Where the customer is sent once paid, `checkout_session_id` appended.
    pub success_url: Option<String>,

    /// The trial the subscription it creates asks for, as sent, its plans by code; absent when
    /// left out (the chosen offer's).
    pub trial: Option<SubscriptionTrialInput>,

    /// What it buys.
    pub r#type: CheckoutKind,

    /// The hosted page, while the customer can pay.
    pub url: Option<String>,

    /// On creation, what its subscription would be accepted with: `plan_sold_for_mismatch` (the
    /// plan is sold for another target), `metric_not_attributed` (its resource would never bill
    /// some metrics it prices).
    pub warnings: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckoutSession {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<CheckoutAddOn>,
        coupons: Vec<CouponRef>,
        created_at: chrono::DateTime<chrono::Utc>,
        customer: CustomerRef,
        id: impl Into<CheckoutSessionId>,
        invoicing: CheckoutInvoicing,
        plan: PlanRef,
        status: impl Into<CheckoutStatus>,
        r#type: impl Into<CheckoutKind>,
    ) -> Self {
        Self {
            add_ons,
            after_trial: None,
            billing_day_anchor: None,
            cancel_url: None,
            completed_at: None,
            coupons,
            created_at,
            customer,
            end_date: None,
            expires_at: None,
            id: id.into(),
            invoicing,
            metadata: None,
            metrics_not_attributed: None,
            offer: None,
            plan,
            resource: None,
            start_date: None,
            status: status.into(),
            subscription: None,
            success_url: None,
            trial: None,
            r#type: r#type.into(),
            url: None,
            warnings: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CheckoutSession {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.optional("after_trial")?;
        let field_2 = fields.optional("billing_day_anchor")?;
        let field_3 = fields.optional("cancel_url")?;
        let field_4 = fields.optional("completed_at")?;
        let field_5 = fields.required("coupons")?;
        let field_6 = fields.required("created_at")?;
        let field_7 = fields.required("customer")?;
        let field_8 = fields.optional("end_date")?;
        let field_9 = fields.optional("expires_at")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.required("invoicing")?;
        let field_12 = fields.optional("metadata")?;
        let field_13 = fields.optional("metrics_not_attributed")?;
        let field_14 = fields.optional("offer")?;
        let field_15 = fields.required("plan")?;
        let field_16 = fields.optional("resource")?;
        let field_17 = fields.optional("start_date")?;
        let field_18 = fields.required("status")?;
        let field_19 = fields.optional("subscription")?;
        let field_20 = fields.optional("success_url")?;
        let field_21 = fields.optional("trial")?;
        let field_22 = fields.required("type")?;
        let field_23 = fields.optional("url")?;
        let field_24 = fields.optional("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            after_trial: field_1,
            billing_day_anchor: field_2,
            cancel_url: field_3,
            completed_at: field_4,
            coupons: field_5,
            created_at: field_6,
            customer: field_7,
            end_date: field_8,
            expires_at: field_9,
            id: field_10,
            invoicing: field_11,
            metadata: field_12,
            metrics_not_attributed: field_13,
            offer: field_14,
            plan: field_15,
            resource: field_16,
            start_date: field_17,
            status: field_18,
            subscription: field_19,
            success_url: field_20,
            trial: field_21,
            r#type: field_22,
            url: field_23,
            warnings: field_24,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CheckoutSession {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "after_trial", &self.after_trial)?;
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "cancel_url", &self.cancel_url)?;
        crate::models::codec::put_some(out, "completed_at", &self.completed_at)?;
        out.put("coupons", &self.coupons)?;
        out.put("created_at", &self.created_at)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("id", &self.id)?;
        out.put("invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(
            out,
            "metrics_not_attributed",
            &self.metrics_not_attributed,
        )?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "start_date", &self.start_date)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "success_url", &self.success_url)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "url", &self.url)?;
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
