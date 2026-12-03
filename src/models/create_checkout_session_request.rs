// this file is @generated
use super::{
    coupon_id::CouponId, create_subscription_add_on::CreateSubscriptionAddOn,
    create_subscription_components::CreateSubscriptionComponents,
    payment_methods_config::PaymentMethodsConfig, plan_version_id::PlanVersionId,
};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateCheckoutSessionRequest {
    pub add_ons: Option<Option<Vec<CreateSubscriptionAddOn>>>,

    /// If false, invoices will stay in Draft until manually reviewed and finalized. Default is true.
    pub auto_advance_invoices: Option<Option<bool>>,

    pub billing_day_anchor: Option<Option<i32>>,

    pub billing_start_date: Option<Option<chrono::NaiveDate>>,

    /// Absolute http(s) URL offered to the customer to leave the checkout without paying.
    pub cancel_url: Option<Option<String>>,

    /// Automatically try to charge the customer's configured payment method on finalize. Default is true.
    pub charge_automatically: Option<Option<bool>>,

    pub components: Option<Option<CreateSubscriptionComponents>>,

    /// Code of the coupon to apply, used only when `coupon_ids` is empty. It names the coupon with
    /// exactly that code, else the only live coupon equal to it ignoring the case of ASCII
    /// letters. An unknown or ambiguous code is refused with 400. If the code no longer names a
    /// usable coupon when the customer pays, the payment is refused and nothing is charged.
    pub coupon_code: Option<Option<String>>,

    pub coupon_ids: Option<Vec<CouponId>>,

    /// Customer ID or alias
    pub customer_id: String,

    pub end_date: Option<Option<chrono::NaiveDate>>,

    /// Session expiry time in hours. Default is 1 hour for self-serve checkout.
    pub expires_in_hours: Option<Option<i32>>,

    pub invoice_memo: Option<Option<String>>,

    pub invoice_threshold: Option<Option<rust_decimal::Decimal>>,

    pub metadata: Option<serde_json::Value>,

    pub net_terms: Option<Option<i32>>,

    /// The plan option bought, by alias (e.g. `annual`, as the plan names it) or id; one the plan
    /// sells in the customer's currency, else refused with 400. Defaults to the plan's default
    /// option sold in that currency.
    pub option: Option<Option<String>>,

    /// Payment methods configuration. If not specified, inherits from the invoicing entity.
    pub payment_methods_config: Option<Option<PaymentMethodsConfig>>,

    pub plan_version_id: PlanVersionId,

    pub purchase_order: Option<Option<String>>,

    /// One of the customer's stored resources the subscription is for; omit for the customer.
    pub resource_id: Option<Option<String>>,

    /// Absolute http(s) URL the customer is sent to after a successful checkout.
    /// `checkout_session_id` is appended as a query parameter. Without it the customer stays on
    /// the hosted confirmation page.
    pub success_url: Option<Option<String>>,

    pub trial_duration_days: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCheckoutSessionRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer_id: impl Into<String>, plan_version_id: impl Into<PlanVersionId>) -> Self {
        Self {
            add_ons: None,
            auto_advance_invoices: None,
            billing_day_anchor: None,
            billing_start_date: None,
            cancel_url: None,
            charge_automatically: None,
            components: None,
            coupon_code: None,
            coupon_ids: None,
            customer_id: customer_id.into(),
            end_date: None,
            expires_in_hours: None,
            invoice_memo: None,
            invoice_threshold: None,
            metadata: None,
            net_terms: None,
            option: None,
            payment_methods_config: None,
            plan_version_id: plan_version_id.into(),
            purchase_order: None,
            resource_id: None,
            success_url: None,
            trial_duration_days: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<CreateSubscriptionAddOn>>) -> Self {
        self.add_ons = Some(Some(add_ons.into()));
        self
    }

    /// Sends `add_ons` as `null`, clearing it.
    #[must_use]
    pub fn clear_add_ons(mut self) -> Self {
        self.add_ons = Some(None);
        self
    }

    /// Sets `auto_advance_invoices`.
    #[must_use]
    pub fn auto_advance_invoices(mut self, auto_advance_invoices: impl Into<bool>) -> Self {
        self.auto_advance_invoices = Some(Some(auto_advance_invoices.into()));
        self
    }

    /// Sends `auto_advance_invoices` as `null`, clearing it.
    #[must_use]
    pub fn clear_auto_advance_invoices(mut self) -> Self {
        self.auto_advance_invoices = Some(None);
        self
    }

    /// Sets `billing_day_anchor`.
    #[must_use]
    pub fn billing_day_anchor(mut self, billing_day_anchor: impl Into<i32>) -> Self {
        self.billing_day_anchor = Some(Some(billing_day_anchor.into()));
        self
    }

    /// Sends `billing_day_anchor` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing_day_anchor(mut self) -> Self {
        self.billing_day_anchor = Some(None);
        self
    }

    /// Sets `billing_start_date`.
    #[must_use]
    pub fn billing_start_date(mut self, billing_start_date: impl Into<chrono::NaiveDate>) -> Self {
        self.billing_start_date = Some(Some(billing_start_date.into()));
        self
    }

    /// Sends `billing_start_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing_start_date(mut self) -> Self {
        self.billing_start_date = Some(None);
        self
    }

    /// Sets `cancel_url`.
    #[must_use]
    pub fn cancel_url(mut self, cancel_url: impl Into<String>) -> Self {
        self.cancel_url = Some(Some(cancel_url.into()));
        self
    }

    /// Sends `cancel_url` as `null`, clearing it.
    #[must_use]
    pub fn clear_cancel_url(mut self) -> Self {
        self.cancel_url = Some(None);
        self
    }

    /// Sets `charge_automatically`.
    #[must_use]
    pub fn charge_automatically(mut self, charge_automatically: impl Into<bool>) -> Self {
        self.charge_automatically = Some(Some(charge_automatically.into()));
        self
    }

    /// Sends `charge_automatically` as `null`, clearing it.
    #[must_use]
    pub fn clear_charge_automatically(mut self) -> Self {
        self.charge_automatically = Some(None);
        self
    }

    /// Sets `components`.
    #[must_use]
    pub fn components(mut self, components: impl Into<CreateSubscriptionComponents>) -> Self {
        self.components = Some(Some(components.into()));
        self
    }

    /// Sends `components` as `null`, clearing it.
    #[must_use]
    pub fn clear_components(mut self) -> Self {
        self.components = Some(None);
        self
    }

    /// Sets `coupon_code`.
    #[must_use]
    pub fn coupon_code(mut self, coupon_code: impl Into<String>) -> Self {
        self.coupon_code = Some(Some(coupon_code.into()));
        self
    }

    /// Sends `coupon_code` as `null`, clearing it.
    #[must_use]
    pub fn clear_coupon_code(mut self) -> Self {
        self.coupon_code = Some(None);
        self
    }

    /// Sets `coupon_ids`.
    #[must_use]
    pub fn coupon_ids(mut self, coupon_ids: impl Into<Vec<CouponId>>) -> Self {
        self.coupon_ids = Some(coupon_ids.into());
        self
    }

    /// Sets `end_date`.
    #[must_use]
    pub fn end_date(mut self, end_date: impl Into<chrono::NaiveDate>) -> Self {
        self.end_date = Some(Some(end_date.into()));
        self
    }

    /// Sends `end_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_end_date(mut self) -> Self {
        self.end_date = Some(None);
        self
    }

    /// Sets `expires_in_hours`.
    #[must_use]
    pub fn expires_in_hours(mut self, expires_in_hours: impl Into<i32>) -> Self {
        self.expires_in_hours = Some(Some(expires_in_hours.into()));
        self
    }

    /// Sends `expires_in_hours` as `null`, clearing it.
    #[must_use]
    pub fn clear_expires_in_hours(mut self) -> Self {
        self.expires_in_hours = Some(None);
        self
    }

    /// Sets `invoice_memo`.
    #[must_use]
    pub fn invoice_memo(mut self, invoice_memo: impl Into<String>) -> Self {
        self.invoice_memo = Some(Some(invoice_memo.into()));
        self
    }

    /// Sends `invoice_memo` as `null`, clearing it.
    #[must_use]
    pub fn clear_invoice_memo(mut self) -> Self {
        self.invoice_memo = Some(None);
        self
    }

    /// Sets `invoice_threshold`.
    #[must_use]
    pub fn invoice_threshold(
        mut self,
        invoice_threshold: impl Into<rust_decimal::Decimal>,
    ) -> Self {
        self.invoice_threshold = Some(Some(invoice_threshold.into()));
        self
    }

    /// Sends `invoice_threshold` as `null`, clearing it.
    #[must_use]
    pub fn clear_invoice_threshold(mut self) -> Self {
        self.invoice_threshold = Some(None);
        self
    }

    /// Sets `metadata`.
    #[must_use]
    pub fn metadata(mut self, metadata: impl Into<serde_json::Value>) -> Self {
        self.metadata = Some(metadata.into());
        self
    }

    /// Sets `net_terms`.
    #[must_use]
    pub fn net_terms(mut self, net_terms: impl Into<i32>) -> Self {
        self.net_terms = Some(Some(net_terms.into()));
        self
    }

    /// Sends `net_terms` as `null`, clearing it.
    #[must_use]
    pub fn clear_net_terms(mut self) -> Self {
        self.net_terms = Some(None);
        self
    }

    /// Sets `option`.
    #[must_use]
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.option = Some(Some(option.into()));
        self
    }

    /// Sends `option` as `null`, clearing it.
    #[must_use]
    pub fn clear_option(mut self) -> Self {
        self.option = Some(None);
        self
    }

    /// Sets `payment_methods_config`.
    #[must_use]
    pub fn payment_methods_config(
        mut self,
        payment_methods_config: impl Into<PaymentMethodsConfig>,
    ) -> Self {
        self.payment_methods_config = Some(Some(payment_methods_config.into()));
        self
    }

    /// Sends `payment_methods_config` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_methods_config(mut self) -> Self {
        self.payment_methods_config = Some(None);
        self
    }

    /// Sets `purchase_order`.
    #[must_use]
    pub fn purchase_order(mut self, purchase_order: impl Into<String>) -> Self {
        self.purchase_order = Some(Some(purchase_order.into()));
        self
    }

    /// Sends `purchase_order` as `null`, clearing it.
    #[must_use]
    pub fn clear_purchase_order(mut self) -> Self {
        self.purchase_order = Some(None);
        self
    }

    /// Sets `resource_id`.
    #[must_use]
    pub fn resource_id(mut self, resource_id: impl Into<String>) -> Self {
        self.resource_id = Some(Some(resource_id.into()));
        self
    }

    /// Sends `resource_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource_id(mut self) -> Self {
        self.resource_id = Some(None);
        self
    }

    /// Sets `success_url`.
    #[must_use]
    pub fn success_url(mut self, success_url: impl Into<String>) -> Self {
        self.success_url = Some(Some(success_url.into()));
        self
    }

    /// Sends `success_url` as `null`, clearing it.
    #[must_use]
    pub fn clear_success_url(mut self) -> Self {
        self.success_url = Some(None);
        self
    }

    /// Sets `trial_duration_days`.
    #[must_use]
    pub fn trial_duration_days(mut self, trial_duration_days: impl Into<i32>) -> Self {
        self.trial_duration_days = Some(Some(trial_duration_days.into()));
        self
    }

    /// Sends `trial_duration_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_trial_duration_days(mut self) -> Self {
        self.trial_duration_days = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateCheckoutSessionRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("add_ons")?;
        let field_1 = fields.nullable("auto_advance_invoices")?;
        let field_2 = fields.nullable("billing_day_anchor")?;
        let field_3 = fields.nullable("billing_start_date")?;
        let field_4 = fields.nullable("cancel_url")?;
        let field_5 = fields.nullable("charge_automatically")?;
        let field_6 = fields.nullable("components")?;
        let field_7 = fields.nullable("coupon_code")?;
        let field_8 = fields.optional("coupon_ids")?;
        let field_9 = fields.required("customer_id")?;
        let field_10 = fields.nullable("end_date")?;
        let field_11 = fields.nullable("expires_in_hours")?;
        let field_12 = fields.nullable("invoice_memo")?;
        let field_13 = fields.nullable("invoice_threshold")?;
        let field_14 = fields.optional("metadata")?;
        let field_15 = fields.nullable("net_terms")?;
        let field_16 = fields.nullable("option")?;
        let field_17 = fields.nullable("payment_methods_config")?;
        let field_18 = fields.required("plan_version_id")?;
        let field_19 = fields.nullable("purchase_order")?;
        let field_20 = fields.nullable("resource_id")?;
        let field_21 = fields.nullable("success_url")?;
        let field_22 = fields.nullable("trial_duration_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            auto_advance_invoices: field_1,
            billing_day_anchor: field_2,
            billing_start_date: field_3,
            cancel_url: field_4,
            charge_automatically: field_5,
            components: field_6,
            coupon_code: field_7,
            coupon_ids: field_8,
            customer_id: field_9,
            end_date: field_10,
            expires_in_hours: field_11,
            invoice_memo: field_12,
            invoice_threshold: field_13,
            metadata: field_14,
            net_terms: field_15,
            option: field_16,
            payment_methods_config: field_17,
            plan_version_id: field_18,
            purchase_order: field_19,
            resource_id: field_20,
            success_url: field_21,
            trial_duration_days: field_22,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCheckoutSessionRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "auto_advance_invoices", &self.auto_advance_invoices)?;
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "billing_start_date", &self.billing_start_date)?;
        crate::models::codec::put_some(out, "cancel_url", &self.cancel_url)?;
        crate::models::codec::put_some(out, "charge_automatically", &self.charge_automatically)?;
        crate::models::codec::put_some(out, "components", &self.components)?;
        crate::models::codec::put_some(out, "coupon_code", &self.coupon_code)?;
        crate::models::codec::put_some(out, "coupon_ids", &self.coupon_ids)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "expires_in_hours", &self.expires_in_hours)?;
        crate::models::codec::put_some(out, "invoice_memo", &self.invoice_memo)?;
        crate::models::codec::put_some(out, "invoice_threshold", &self.invoice_threshold)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(out, "net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(
            out,
            "payment_methods_config",
            &self.payment_methods_config,
        )?;
        out.put("plan_version_id", &self.plan_version_id)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        crate::models::codec::put_some(out, "success_url", &self.success_url)?;
        crate::models::codec::put_some(out, "trial_duration_days", &self.trial_duration_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCheckoutSessionRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCheckoutSessionRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
