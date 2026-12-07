// this file is @generated
use super::{
    activation::Activation, create_charges::CreateCharges, create_phase::CreatePhase,
    create_subscription_add_on::CreateSubscriptionAddOn, entitlement_input::EntitlementInput,
    invoicing_input::InvoicingInput, payment_methods::PaymentMethods, quote_term::QuoteTerm,
    resource_name::ResourceName, subscription_minimum_input::SubscriptionMinimumInput,
    subscription_offer_input::SubscriptionOfferInput,
    subscription_portal_input::SubscriptionPortalInput,
    subscription_trial_input::SubscriptionTrialInput,
};

/// A subscription to create: a customer on a published version of a plan, in one of its
/// options, with its seats, levels, price overrides, own charges, add-ons and coupons.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateSubscription {
    /// What starts it; `on_start` when left out.
    pub activation: Option<Activation>,

    /// Add-ons bought with it, 100 at most.
    pub add_ons: Option<Vec<CreateSubscriptionAddOn>>,

    /// The day of the month periods start on, 1 to 31; the start date's when left out.
    pub billing_day_anchor: Option<Option<i32>>,

    /// How its charges differ from its plan's: prices overridden, charges added or left out.
    pub charges: Option<CreateCharges>,

    /// Coupons, by id (`cou_…`) or code, 20 at most, each checked as a creation redeems it
    /// (a refusal at `/coupons/*`).
    pub coupons: Option<Vec<String>>,

    /// What it is sold in (ISO 4217): its customer's, another refused (no need to send it). A
    /// customer without one buys in the one sent, required unless the plan bills nothing, and
    /// adopts it once billed.
    pub currency: Option<Option<String>>,

    /// Validated against the tenant's custom property definitions.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// The customer's id, or its external id.
    pub customer: String,

    /// The day it stops renewing and completes; it renews until cancelled when left out.
    pub end_date: Option<Option<chrono::NaiveDate>>,

    /// The subscription's own entitlement rows, above its plan's (`set` only).
    pub entitlement_overrides: Option<Vec<EntitlementInput>>,

    /// The integrator's own id, unique per tenant, 1 to 255 bytes; paths take it in place of the
    /// id. One taken answers `409 code_taken`.
    pub external_id: Option<Option<String>>,

    /// How it is invoiced.
    pub invoicing: Option<InvoicingInput>,

    /// The level of each usage-levels charge, by product code, as the usage it includes:
    /// `{"api": "10000"}`. The lowest when left out.
    pub levels: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// Its minimum: the plan's when left out, none, or its own (Enterprise).
    pub minimum: Option<Option<SubscriptionMinimumInput>>,

    /// What it is given beside its plan: its trial and grants. Left out, the plan's start offer,
    /// nothing when the customer already had it; `plan` or a catalog offer the
    /// customer already had is refused (`already_redeemed` at `/offer`).
    pub offer: Option<Option<SubscriptionOfferInput>>,

    /// The option's alias; the first the currency sells when left out.
    pub option: Option<Option<String>>,

    /// How its invoices are paid; as its invoicing entity offers when left out.
    pub payment_methods: Option<Option<PaymentMethods>>,

    /// Its phases, in place of its plan version's: the plan's when left out, none when empty.
    /// Phases of its own are Enterprise.
    pub phases: Option<Option<Vec<CreatePhase>>>,

    /// The plan, by code or id.
    pub plan: String,

    /// How the customer portal treats it (a plan feature): a portal policy in place of its
    /// plan's default, and actions set over the policy. Left out, it follows its plan's default.
    pub portal: Option<Option<SubscriptionPortalInput>>,

    /// The starting count of each managed quantity its seat charges count, by code: `{"users": "12"}`.
    pub quantities: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// A stored resource of the customer to subscribe for, `{"id": …}` or
    /// `{"type": …, "key": …}`; the whole customer when left out.
    pub resource: Option<Option<ResourceName>>,

    /// With a past `start_date`: no invoice for the periods before the current one, which it
    /// starts in (a subscription moved from another system). False when left out.
    pub skip_past_invoices: Option<bool>,

    /// The day it starts; today when left out. A past date bills the periods since, unless
    /// `skip_past_invoices`.
    pub start_date: Option<Option<chrono::NaiveDate>>,

    /// Its contract term, in place of its plan version's default (Enterprise): the plan's when
    /// left out, none when `null`.
    pub term: Option<Option<QuoteTerm>>,

    /// A trial in place of the chosen offer's: none, or one of its own terms. Left out (or
    /// `null`), the chosen offer's.
    pub trial: Option<Option<SubscriptionTrialInput>>,

    /// A published version's number; the active one when left out.
    pub version: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateSubscription {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: impl Into<String>, plan: impl Into<String>) -> Self {
        Self {
            activation: None,
            add_ons: None,
            billing_day_anchor: None,
            charges: None,
            coupons: None,
            currency: None,
            custom_properties: None,
            customer: customer.into(),
            end_date: None,
            entitlement_overrides: None,
            external_id: None,
            invoicing: None,
            levels: None,
            minimum: None,
            offer: None,
            option: None,
            payment_methods: None,
            phases: None,
            plan: plan.into(),
            portal: None,
            quantities: None,
            resource: None,
            skip_past_invoices: None,
            start_date: None,
            term: None,
            trial: None,
            version: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `activation`.
    #[must_use]
    pub fn activation(mut self, activation: impl Into<Activation>) -> Self {
        self.activation = Some(activation.into());
        self
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<CreateSubscriptionAddOn>>) -> Self {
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

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(
        mut self,
        custom_properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.custom_properties = Some(Some(custom_properties.into()));
        self
    }

    /// Sends `custom_properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_custom_properties(mut self) -> Self {
        self.custom_properties = Some(None);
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

    /// Sets `entitlement_overrides`.
    #[must_use]
    pub fn entitlement_overrides(
        mut self,
        entitlement_overrides: impl Into<Vec<EntitlementInput>>,
    ) -> Self {
        self.entitlement_overrides = Some(entitlement_overrides.into());
        self
    }

    /// Sets `external_id`.
    #[must_use]
    pub fn external_id(mut self, external_id: impl Into<String>) -> Self {
        self.external_id = Some(Some(external_id.into()));
        self
    }

    /// Sends `external_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_external_id(mut self) -> Self {
        self.external_id = Some(None);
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

    /// Sets `minimum`.
    #[must_use]
    pub fn minimum(mut self, minimum: impl Into<SubscriptionMinimumInput>) -> Self {
        self.minimum = Some(Some(minimum.into()));
        self
    }

    /// Sends `minimum` as `null`, clearing it.
    #[must_use]
    pub fn clear_minimum(mut self) -> Self {
        self.minimum = Some(None);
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

    /// Sets `payment_methods`.
    #[must_use]
    pub fn payment_methods(mut self, payment_methods: impl Into<PaymentMethods>) -> Self {
        self.payment_methods = Some(Some(payment_methods.into()));
        self
    }

    /// Sends `payment_methods` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_methods(mut self) -> Self {
        self.payment_methods = Some(None);
        self
    }

    /// Sets `phases`.
    #[must_use]
    pub fn phases(mut self, phases: impl Into<Vec<CreatePhase>>) -> Self {
        self.phases = Some(Some(phases.into()));
        self
    }

    /// Sends `phases` as `null`, clearing it.
    #[must_use]
    pub fn clear_phases(mut self) -> Self {
        self.phases = Some(None);
        self
    }

    /// Sets `portal`.
    #[must_use]
    pub fn portal(mut self, portal: impl Into<SubscriptionPortalInput>) -> Self {
        self.portal = Some(Some(portal.into()));
        self
    }

    /// Sends `portal` as `null`, clearing it.
    #[must_use]
    pub fn clear_portal(mut self) -> Self {
        self.portal = Some(None);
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

    /// Sets `skip_past_invoices`.
    #[must_use]
    pub fn skip_past_invoices(mut self, skip_past_invoices: impl Into<bool>) -> Self {
        self.skip_past_invoices = Some(skip_past_invoices.into());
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

    /// Sets `term`.
    #[must_use]
    pub fn term(mut self, term: impl Into<QuoteTerm>) -> Self {
        self.term = Some(Some(term.into()));
        self
    }

    /// Sends `term` as `null`, clearing it.
    #[must_use]
    pub fn clear_term(mut self) -> Self {
        self.term = Some(None);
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

impl crate::models::codec::Decode for CreateSubscription {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activation")?;
        let field_1 = fields.optional("add_ons")?;
        let field_2 = fields.nullable("billing_day_anchor")?;
        let field_3 = fields.optional("charges")?;
        let field_4 = fields.optional("coupons")?;
        let field_5 = fields.nullable("currency")?;
        let field_6 = fields.nullable("custom_properties")?;
        let field_7 = fields.required("customer")?;
        let field_8 = fields.nullable("end_date")?;
        let field_9 = fields.optional("entitlement_overrides")?;
        let field_10 = fields.nullable("external_id")?;
        let field_11 = fields.optional("invoicing")?;
        let field_12 = fields.optional("levels")?;
        let field_13 = fields.nullable("minimum")?;
        let field_14 = fields.nullable("offer")?;
        let field_15 = fields.nullable("option")?;
        let field_16 = fields.nullable("payment_methods")?;
        let field_17 = fields.nullable("phases")?;
        let field_18 = fields.required("plan")?;
        let field_19 = fields.nullable("portal")?;
        let field_20 = fields.optional("quantities")?;
        let field_21 = fields.nullable("resource")?;
        let field_22 = fields.optional("skip_past_invoices")?;
        let field_23 = fields.nullable("start_date")?;
        let field_24 = fields.nullable("term")?;
        let field_25 = fields.nullable("trial")?;
        let field_26 = fields.nullable("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            activation: field_0,
            add_ons: field_1,
            billing_day_anchor: field_2,
            charges: field_3,
            coupons: field_4,
            currency: field_5,
            custom_properties: field_6,
            customer: field_7,
            end_date: field_8,
            entitlement_overrides: field_9,
            external_id: field_10,
            invoicing: field_11,
            levels: field_12,
            minimum: field_13,
            offer: field_14,
            option: field_15,
            payment_methods: field_16,
            phases: field_17,
            plan: field_18,
            portal: field_19,
            quantities: field_20,
            resource: field_21,
            skip_past_invoices: field_22,
            start_date: field_23,
            term: field_24,
            trial: field_25,
            version: field_26,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateSubscription {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activation", &self.activation)?;
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "charges", &self.charges)?;
        crate::models::codec::put_some(out, "coupons", &self.coupons)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "entitlement_overrides", &self.entitlement_overrides)?;
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        crate::models::codec::put_some(out, "invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "levels", &self.levels)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(out, "payment_methods", &self.payment_methods)?;
        crate::models::codec::put_some(out, "phases", &self.phases)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "portal", &self.portal)?;
        crate::models::codec::put_some(out, "quantities", &self.quantities)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "skip_past_invoices", &self.skip_past_invoices)?;
        crate::models::codec::put_some(out, "start_date", &self.start_date)?;
        crate::models::codec::put_some(out, "term", &self.term)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateSubscription {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateSubscription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
