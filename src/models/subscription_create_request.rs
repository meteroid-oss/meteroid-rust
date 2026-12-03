// this file is @generated
use super::{
    create_subscription_add_on::CreateSubscriptionAddOn,
    create_subscription_components::CreateSubscriptionComponents,
    payment_methods_config::PaymentMethodsConfig, plan_id::PlanId, resource_id::ResourceId,
    subscription_activation_condition_enum::SubscriptionActivationConditionEnum,
    usage_filter::UsageFilter,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SubscriptionCreateRequest {
    pub activation_condition: SubscriptionActivationConditionEnum,

    pub add_ons: Option<Vec<CreateSubscriptionAddOn>>,

    pub auto_advance_invoices: Option<bool>,

    /// Historical import mode: when true, invoices finalized for this subscription keep their
    /// billing-period date as the invoice date instead of being stamped with the emission date.
    pub backdate_invoices: Option<bool>,

    pub billing_day_anchor: Option<Option<i32>>,

    pub charge_automatically: Option<bool>,

    /// Codes of the coupons to apply. A code matches whatever the case of its ASCII letters; when
    /// several coupons differ from it only in that case, the one with exactly that code applies. A
    /// code that names no live coupon, or several differing only in case, refuses the request with
    /// 400 listing the codes (unknown codes used to be ignored silently).
    pub coupon_codes: Option<Vec<String>>,

    /// User-defined custom property values, keyed by definition `key`. Validated against the
    /// tenant's subscription definitions.
    pub custom_properties: Option<serde_json::Value>,

    pub customer_id_or_alias: String,

    pub end_date: Option<chrono::NaiveDate>,

    pub invoice_memo: Option<String>,

    pub net_terms: Option<i32>,

    /// The plan option bought, by its alias (e.g. `annual`, as the plan names it) or id; one sold
    /// in the customer's currency. Omitted: the plan's default option sold in that currency, or
    /// the option whose prices bill on the `billing_period`s given in `price_components`.
    pub option: Option<String>,

    /// Payment methods configuration. If not specified, inherits from the invoicing entity.
    pub payment_methods_config: Option<PaymentMethodsConfig>,

    pub plan_id: PlanId,

    pub price_components: Option<CreateSubscriptionComponents>,

    pub purchase_order: Option<Option<String>>,

    /// A stored resource of the customer to subscribe for. Omit for the whole customer.
    pub resource_id: Option<ResourceId>,

    /// Migration mode: when true with a past start_date, skip creating invoices for past cycles.
    /// The subscription will be set to the current billing period with correct cycle_index.
    pub skip_past_invoices: Option<bool>,

    pub start_date: chrono::NaiveDate,

    pub trial_days: Option<i32>,

    /// Deprecated, use `resource_id`: the customer's resource of the type keyed by `property`
    /// alone, with `value` as its key value, created when missing. Refused (400) when a usage
    /// metric the plan prices is not attributed to that type.
    pub usage_filter: Option<UsageFilter>,

    pub version: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionCreateRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        activation_condition: impl Into<SubscriptionActivationConditionEnum>,
        customer_id_or_alias: impl Into<String>,
        plan_id: impl Into<PlanId>,
        start_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            activation_condition: activation_condition.into(),
            add_ons: None,
            auto_advance_invoices: None,
            backdate_invoices: None,
            billing_day_anchor: None,
            charge_automatically: None,
            coupon_codes: None,
            custom_properties: None,
            customer_id_or_alias: customer_id_or_alias.into(),
            end_date: None,
            invoice_memo: None,
            net_terms: None,
            option: None,
            payment_methods_config: None,
            plan_id: plan_id.into(),
            price_components: None,
            purchase_order: None,
            resource_id: None,
            skip_past_invoices: None,
            start_date,
            trial_days: None,
            usage_filter: None,
            version: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<CreateSubscriptionAddOn>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `auto_advance_invoices`.
    #[must_use]
    pub fn auto_advance_invoices(mut self, auto_advance_invoices: impl Into<bool>) -> Self {
        self.auto_advance_invoices = Some(auto_advance_invoices.into());
        self
    }

    /// Sets `backdate_invoices`.
    #[must_use]
    pub fn backdate_invoices(mut self, backdate_invoices: impl Into<bool>) -> Self {
        self.backdate_invoices = Some(backdate_invoices.into());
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

    /// Sets `charge_automatically`.
    #[must_use]
    pub fn charge_automatically(mut self, charge_automatically: impl Into<bool>) -> Self {
        self.charge_automatically = Some(charge_automatically.into());
        self
    }

    /// Sets `coupon_codes`.
    #[must_use]
    pub fn coupon_codes(mut self, coupon_codes: impl Into<Vec<String>>) -> Self {
        self.coupon_codes = Some(coupon_codes.into());
        self
    }

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(mut self, custom_properties: impl Into<serde_json::Value>) -> Self {
        self.custom_properties = Some(custom_properties.into());
        self
    }

    /// Sets `end_date`.
    #[must_use]
    pub fn end_date(mut self, end_date: impl Into<chrono::NaiveDate>) -> Self {
        self.end_date = Some(end_date.into());
        self
    }

    /// Sets `invoice_memo`.
    #[must_use]
    pub fn invoice_memo(mut self, invoice_memo: impl Into<String>) -> Self {
        self.invoice_memo = Some(invoice_memo.into());
        self
    }

    /// Sets `net_terms`.
    #[must_use]
    pub fn net_terms(mut self, net_terms: impl Into<i32>) -> Self {
        self.net_terms = Some(net_terms.into());
        self
    }

    /// Sets `option`.
    #[must_use]
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.option = Some(option.into());
        self
    }

    /// Sets `payment_methods_config`.
    #[must_use]
    pub fn payment_methods_config(
        mut self,
        payment_methods_config: impl Into<PaymentMethodsConfig>,
    ) -> Self {
        self.payment_methods_config = Some(payment_methods_config.into());
        self
    }

    /// Sets `price_components`.
    #[must_use]
    pub fn price_components(
        mut self,
        price_components: impl Into<CreateSubscriptionComponents>,
    ) -> Self {
        self.price_components = Some(price_components.into());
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
    pub fn resource_id(mut self, resource_id: impl Into<ResourceId>) -> Self {
        self.resource_id = Some(resource_id.into());
        self
    }

    /// Sets `skip_past_invoices`.
    #[must_use]
    pub fn skip_past_invoices(mut self, skip_past_invoices: impl Into<bool>) -> Self {
        self.skip_past_invoices = Some(skip_past_invoices.into());
        self
    }

    /// Sets `trial_days`.
    #[must_use]
    pub fn trial_days(mut self, trial_days: impl Into<i32>) -> Self {
        self.trial_days = Some(trial_days.into());
        self
    }

    /// Sets `usage_filter`.
    #[must_use]
    pub fn usage_filter(mut self, usage_filter: impl Into<UsageFilter>) -> Self {
        self.usage_filter = Some(usage_filter.into());
        self
    }

    /// Sets `version`.
    #[must_use]
    pub fn version(mut self, version: impl Into<i32>) -> Self {
        self.version = Some(version.into());
        self
    }
}

impl crate::models::codec::Decode for SubscriptionCreateRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("activation_condition")?;
        let field_1 = fields.optional("add_ons")?;
        let field_2 = fields.optional("auto_advance_invoices")?;
        let field_3 = fields.optional("backdate_invoices")?;
        let field_4 = fields.nullable("billing_day_anchor")?;
        let field_5 = fields.optional("charge_automatically")?;
        let field_6 = fields.optional("coupon_codes")?;
        let field_7 = fields.optional("custom_properties")?;
        let field_8 = fields.required("customer_id_or_alias")?;
        let field_9 = fields.optional("end_date")?;
        let field_10 = fields.optional("invoice_memo")?;
        let field_11 = fields.optional("net_terms")?;
        let field_12 = fields.optional("option")?;
        let field_13 = fields.optional("payment_methods_config")?;
        let field_14 = fields.required("plan_id")?;
        let field_15 = fields.optional("price_components")?;
        let field_16 = fields.nullable("purchase_order")?;
        let field_17 = fields.optional("resource_id")?;
        let field_18 = fields.optional("skip_past_invoices")?;
        let field_19 = fields.required("start_date")?;
        let field_20 = fields.optional("trial_days")?;
        let field_21 = fields.optional("usage_filter")?;
        let field_22 = fields.optional("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            activation_condition: field_0,
            add_ons: field_1,
            auto_advance_invoices: field_2,
            backdate_invoices: field_3,
            billing_day_anchor: field_4,
            charge_automatically: field_5,
            coupon_codes: field_6,
            custom_properties: field_7,
            customer_id_or_alias: field_8,
            end_date: field_9,
            invoice_memo: field_10,
            net_terms: field_11,
            option: field_12,
            payment_methods_config: field_13,
            plan_id: field_14,
            price_components: field_15,
            purchase_order: field_16,
            resource_id: field_17,
            skip_past_invoices: field_18,
            start_date: field_19,
            trial_days: field_20,
            usage_filter: field_21,
            version: field_22,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionCreateRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("activation_condition", &self.activation_condition)?;
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "auto_advance_invoices", &self.auto_advance_invoices)?;
        crate::models::codec::put_some(out, "backdate_invoices", &self.backdate_invoices)?;
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "charge_automatically", &self.charge_automatically)?;
        crate::models::codec::put_some(out, "coupon_codes", &self.coupon_codes)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        out.put("customer_id_or_alias", &self.customer_id_or_alias)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "invoice_memo", &self.invoice_memo)?;
        crate::models::codec::put_some(out, "net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(
            out,
            "payment_methods_config",
            &self.payment_methods_config,
        )?;
        out.put("plan_id", &self.plan_id)?;
        crate::models::codec::put_some(out, "price_components", &self.price_components)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        crate::models::codec::put_some(out, "skip_past_invoices", &self.skip_past_invoices)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::put_some(out, "trial_days", &self.trial_days)?;
        crate::models::codec::put_some(out, "usage_filter", &self.usage_filter)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionCreateRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionCreateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
