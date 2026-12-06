// this file is @generated
use super::{
    add_on_purchase::AddOnPurchase, create_charges::CreateCharges, invoicing_input::InvoicingInput,
    resource_name::ResourceName, subscription_offer_input::SubscriptionOfferInput,
    subscription_trial_input::SubscriptionTrialInput,
};

/// A hosted checkout of a plan to create, its purchase named as `POST /subscriptions` names it.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCheckoutSession {
    /// Add-ons bought with it, 100 at most.
    pub add_ons: Option<Vec<AddOnPurchase>>,

    /// The day of the month periods start on, 1 to 31; the start date's when left out.
    pub billing_day_anchor: Option<Option<i32>>,

    /// Absolute http(s) URL offered to the customer to leave without paying.
    pub cancel_url: Option<Option<String>>,

    /// How its charges differ from its plan's: prices overridden, charges added or left out.
    pub charges: Option<CreateCharges>,

    /// Coupons, by id (`cou_…`) or code, 20 at most, each checked at `/coupons/*` and redeemed
    /// when it is paid.
    pub coupons: Option<Vec<String>>,

    /// What it is sold in (ISO 4217): its customer's, another refused (no need to send it). A
    /// customer without one buys in the one sent, required unless the plan bills nothing, and
    /// takes it on with the session.
    pub currency: Option<Option<String>>,

    /// The customer's id, or its external id.
    pub customer: String,

    /// The day the subscription stops renewing; it renews until cancelled when left out.
    pub end_date: Option<Option<chrono::NaiveDate>>,

    /// Hours before it expires, 1 to 8760: 1 by default, 0 for never.
    pub expires_in_hours: Option<Option<i32>>,

    /// How the subscription it creates is invoiced.
    pub invoicing: Option<InvoicingInput>,

    /// The level of each usage-levels charge, by product code, as the usage it includes.
    pub levels: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// The integrator's own key-value data, kept with the session and read back as sent.
    pub metadata: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// What the subscription it creates is given beside its plan: its trial and grants. Left
    /// out, the plan's start offer, nothing when the customer already had it; `plan` or a
    /// catalog offer the customer already had is refused (`already_redeemed`).
    pub offer: Option<Option<SubscriptionOfferInput>>,

    /// The option's alias; the first the currency sells when left out.
    pub option: Option<Option<String>>,

    /// The plan, by code or id.
    pub plan: String,

    /// The starting count of each managed quantity its seat charges count, by code.
    pub quantities: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// A stored resource of the customer the subscription is for, `{"id": …}` or
    /// `{"type": …, "key": …}`; the whole customer when left out.
    pub resource: Option<Option<ResourceName>>,

    /// When billing starts, today or later; the day it is paid when left out or passed by then.
    pub start_date: Option<Option<chrono::NaiveDate>>,

    /// Absolute http(s) URL the customer is sent to once paid, `checkout_session_id` appended.
    pub success_url: Option<Option<String>>,

    /// A trial in place of the chosen offer's: none, or one of its own terms. Left out, the
    /// chosen offer's.
    pub trial: Option<Option<SubscriptionTrialInput>>,

    /// A published version's number; the active one when left out.
    pub version: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCheckoutSession {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: impl Into<String>, plan: impl Into<String>) -> Self {
        Self {
            add_ons: None,
            billing_day_anchor: None,
            cancel_url: None,
            charges: None,
            coupons: None,
            currency: None,
            customer: customer.into(),
            end_date: None,
            expires_in_hours: None,
            invoicing: None,
            levels: None,
            metadata: None,
            offer: None,
            option: None,
            plan: plan.into(),
            quantities: None,
            resource: None,
            start_date: None,
            success_url: None,
            trial: None,
            version: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<AddOnPurchase>>) -> Self {
        self.add_ons = Some(add_ons.into());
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

    /// Sets `charges`.
    #[must_use]
    pub fn charges(mut self, charges: impl Into<CreateCharges>) -> Self {
        self.charges = Some(charges.into());
        self
    }

    /// Sets `coupons`.
    #[must_use]
    pub fn coupons(mut self, coupons: impl Into<Vec<String>>) -> Self {
        self.coupons = Some(coupons.into());
        self
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(Some(currency.into()));
        self
    }

    /// Sends `currency` as `null`, clearing it.
    #[must_use]
    pub fn clear_currency(mut self) -> Self {
        self.currency = Some(None);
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

    /// Sets `invoicing`.
    #[must_use]
    pub fn invoicing(mut self, invoicing: impl Into<InvoicingInput>) -> Self {
        self.invoicing = Some(invoicing.into());
        self
    }

    /// Sets `levels`.
    #[must_use]
    pub fn levels(
        mut self,
        levels: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.levels = Some(levels.into());
        self
    }

    /// Sets `metadata`.
    #[must_use]
    pub fn metadata(
        mut self,
        metadata: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.metadata = Some(Some(metadata.into()));
        self
    }

    /// Sends `metadata` as `null`, clearing it.
    #[must_use]
    pub fn clear_metadata(mut self) -> Self {
        self.metadata = Some(None);
        self
    }

    /// Sets `offer`.
    #[must_use]
    pub fn offer(mut self, offer: impl Into<SubscriptionOfferInput>) -> Self {
        self.offer = Some(Some(offer.into()));
        self
    }

    /// Sends `offer` as `null`, clearing it.
    #[must_use]
    pub fn clear_offer(mut self) -> Self {
        self.offer = Some(None);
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

    /// Sets `quantities`.
    #[must_use]
    pub fn quantities(
        mut self,
        quantities: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.quantities = Some(quantities.into());
        self
    }

    /// Sets `resource`.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<ResourceName>) -> Self {
        self.resource = Some(Some(resource.into()));
        self
    }

    /// Sends `resource` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource(mut self) -> Self {
        self.resource = Some(None);
        self
    }

    /// Sets `start_date`.
    #[must_use]
    pub fn start_date(mut self, start_date: impl Into<chrono::NaiveDate>) -> Self {
        self.start_date = Some(Some(start_date.into()));
        self
    }

    /// Sends `start_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_start_date(mut self) -> Self {
        self.start_date = Some(None);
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

    /// Sets `trial`.
    #[must_use]
    pub fn trial(mut self, trial: impl Into<SubscriptionTrialInput>) -> Self {
        self.trial = Some(Some(trial.into()));
        self
    }

    /// Sends `trial` as `null`, clearing it.
    #[must_use]
    pub fn clear_trial(mut self) -> Self {
        self.trial = Some(None);
        self
    }

    /// Sets `version`.
    #[must_use]
    pub fn version(mut self, version: impl Into<i32>) -> Self {
        self.version = Some(Some(version.into()));
        self
    }

    /// Sends `version` as `null`, clearing it.
    #[must_use]
    pub fn clear_version(mut self) -> Self {
        self.version = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateCheckoutSession {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.nullable("billing_day_anchor")?;
        let field_2 = fields.nullable("cancel_url")?;
        let field_3 = fields.optional("charges")?;
        let field_4 = fields.optional("coupons")?;
        let field_5 = fields.nullable("currency")?;
        let field_6 = fields.required("customer")?;
        let field_7 = fields.nullable("end_date")?;
        let field_8 = fields.nullable("expires_in_hours")?;
        let field_9 = fields.optional("invoicing")?;
        let field_10 = fields.optional("levels")?;
        let field_11 = fields.nullable("metadata")?;
        let field_12 = fields.nullable("offer")?;
        let field_13 = fields.nullable("option")?;
        let field_14 = fields.required("plan")?;
        let field_15 = fields.optional("quantities")?;
        let field_16 = fields.nullable("resource")?;
        let field_17 = fields.nullable("start_date")?;
        let field_18 = fields.nullable("success_url")?;
        let field_19 = fields.nullable("trial")?;
        let field_20 = fields.nullable("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            billing_day_anchor: field_1,
            cancel_url: field_2,
            charges: field_3,
            coupons: field_4,
            currency: field_5,
            customer: field_6,
            end_date: field_7,
            expires_in_hours: field_8,
            invoicing: field_9,
            levels: field_10,
            metadata: field_11,
            offer: field_12,
            option: field_13,
            plan: field_14,
            quantities: field_15,
            resource: field_16,
            start_date: field_17,
            success_url: field_18,
            trial: field_19,
            version: field_20,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCheckoutSession {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "cancel_url", &self.cancel_url)?;
        crate::models::codec::put_some(out, "charges", &self.charges)?;
        crate::models::codec::put_some(out, "coupons", &self.coupons)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "expires_in_hours", &self.expires_in_hours)?;
        crate::models::codec::put_some(out, "invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "levels", &self.levels)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "quantities", &self.quantities)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "start_date", &self.start_date)?;
        crate::models::codec::put_some(out, "success_url", &self.success_url)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCheckoutSession {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCheckoutSession {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
