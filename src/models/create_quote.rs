// this file is @generated
use super::{
    activation::Activation, create_charges::CreateCharges, create_phase::CreatePhase,
    create_subscription_add_on::CreateSubscriptionAddOn, customer_actions::CustomerActions,
    payment_methods::PaymentMethods, quote_invoicing_input::QuoteInvoicingInput,
    quote_minimum_input::QuoteMinimumInput, quote_section::QuoteSection,
    quote_signers::QuoteSigners, quote_term::QuoteTerm, quote_trial::QuoteTrial,
    subscription_offer_input::SubscriptionOfferInput,
};

/// A quote written whole: on create, and to replace a draft or a pending quote nobody signed.
/// What it sells is named as `POST /subscriptions` names it.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateQuote {
    pub activation: Option<Activation>,

    /// Add-ons, each at its catalog price or its own (`override`), 100 at most.
    pub add_ons: Option<Vec<CreateSubscriptionAddOn>>,

    /// 1 to 31.
    pub billing_day_anchor: Option<Option<i32>>,

    /// How its charges differ from its plan's.
    pub charges: Option<CreateCharges>,

    /// Coupon codes, 20 at most.
    pub coupons: Option<Vec<String>>,

    /// Accepted, it converts into its subscription at once; true when left out. False: it is
    /// converted by `POST /quotes/{id}/convert`.
    pub create_subscription_on_acceptance: Option<bool>,

    /// Checked when sent: a quote is in its plan's currency; of a plan that bills nothing, in its
    /// customer's currency, else the tenant's.
    pub currency: Option<Option<String>>,

    /// Validated against the tenant's quote property definitions.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// The customer's id or external id.
    pub customer: String,

    pub customer_actions: Option<Option<CustomerActions>>,

    pub end_date: Option<Option<chrono::NaiveDate>>,

    /// Past it, an unsigned quote expires.
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// The HubSpot deal it is linked to, by id (advanced quoting).
    pub hubspot_deal_id: Option<Option<String>>,

    pub internal_notes: Option<Option<String>>,

    pub invoicing: Option<QuoteInvoicingInput>,

    /// The level of each usage-levels charge, by product code.
    pub levels: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// Its own minimum in place of the plan's (Enterprise); the plan's when left out.
    pub minimum: Option<Option<QuoteMinimumInput>>,

    /// Its number; the next of the tenant's when left out.
    pub number: Option<Option<String>>,

    /// The offer it gives with its subscription: its plan's start offer when left out; `none`
    /// for none; a catalog offer by id.
    pub offer: Option<Option<SubscriptionOfferInput>>,

    /// The option's alias; the first the plan's currency sells when left out.
    pub option: Option<Option<String>>,

    /// Markdown before the pricing.
    pub overview: Option<Option<String>>,

    /// How its subscription's invoices are paid, as `POST /subscriptions` takes it; as the
    /// invoicing entity offers when left out on create. A replace keeps the quote's when left
    /// out, and clears it on `null`.
    pub payment_methods: Option<Option<PaymentMethods>>,

    /// Its price schedule (Enterprise), as a subscription's creation names it.
    pub phases: Option<Option<Vec<CreatePhase>>>,

    /// The plan, by code or id.
    pub plan: String,

    /// The starting count of each managed quantity its seat charges count, by code.
    pub quantities: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    pub sections: Option<Vec<QuoteSection>>,

    pub signers: Option<QuoteSigners>,

    /// The day its subscription starts; the acceptance's when left out.
    pub start_date: Option<Option<chrono::NaiveDate>>,

    /// Its contract term (Enterprise); a quote with a term has no end date. A lock-in or an
    /// early-termination fee (`cancellation`) is Enterprise's full contract terms.
    pub term: Option<Option<QuoteTerm>>,

    /// Markdown after the pricing.
    pub terms: Option<Option<String>>,

    pub trial: Option<Option<QuoteTrial>>,

    /// A published version's number; the active one when left out.
    pub version: Option<Option<i32>>,

    /// The volume agreement its subscription joins on conversion, by id (Enterprise); none when
    /// left out or `null`.
    pub volume_agreement: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateQuote {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: impl Into<String>, plan: impl Into<String>) -> Self {
        Self {
            activation: None,
            add_ons: None,
            billing_day_anchor: None,
            charges: None,
            coupons: None,
            create_subscription_on_acceptance: None,
            currency: None,
            custom_properties: None,
            customer: customer.into(),
            customer_actions: None,
            end_date: None,
            expires_at: None,
            hubspot_deal_id: None,
            internal_notes: None,
            invoicing: None,
            levels: None,
            minimum: None,
            number: None,
            offer: None,
            option: None,
            overview: None,
            payment_methods: None,
            phases: None,
            plan: plan.into(),
            quantities: None,
            sections: None,
            signers: None,
            start_date: None,
            term: None,
            terms: None,
            trial: None,
            version: None,
            volume_agreement: None,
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

    /// Sets `create_subscription_on_acceptance`.
    #[must_use]
    pub fn create_subscription_on_acceptance(
        mut self,
        create_subscription_on_acceptance: impl Into<bool>,
    ) -> Self {
        self.create_subscription_on_acceptance = Some(create_subscription_on_acceptance.into());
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

    /// Sets `customer_actions`.
    #[must_use]
    pub fn customer_actions(mut self, customer_actions: impl Into<CustomerActions>) -> Self {
        self.customer_actions = Some(Some(customer_actions.into()));
        self
    }

    /// Sends `customer_actions` as `null`, clearing it.
    #[must_use]
    pub fn clear_customer_actions(mut self) -> Self {
        self.customer_actions = Some(None);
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

    /// Sets `expires_at`.
    #[must_use]
    pub fn expires_at(mut self, expires_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires_at = Some(Some(expires_at.into()));
        self
    }

    /// Sends `expires_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_expires_at(mut self) -> Self {
        self.expires_at = Some(None);
        self
    }

    /// Sets `hubspot_deal_id`.
    #[must_use]
    pub fn hubspot_deal_id(mut self, hubspot_deal_id: impl Into<String>) -> Self {
        self.hubspot_deal_id = Some(Some(hubspot_deal_id.into()));
        self
    }

    /// Sends `hubspot_deal_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_hubspot_deal_id(mut self) -> Self {
        self.hubspot_deal_id = Some(None);
        self
    }

    /// Sets `internal_notes`.
    #[must_use]
    pub fn internal_notes(mut self, internal_notes: impl Into<String>) -> Self {
        self.internal_notes = Some(Some(internal_notes.into()));
        self
    }

    /// Sends `internal_notes` as `null`, clearing it.
    #[must_use]
    pub fn clear_internal_notes(mut self) -> Self {
        self.internal_notes = Some(None);
        self
    }

    /// Sets `invoicing`.
    #[must_use]
    pub fn invoicing(mut self, invoicing: impl Into<QuoteInvoicingInput>) -> Self {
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
    pub fn minimum(mut self, minimum: impl Into<QuoteMinimumInput>) -> Self {
        self.minimum = Some(Some(minimum.into()));
        self
    }

    /// Sends `minimum` as `null`, clearing it.
    #[must_use]
    pub fn clear_minimum(mut self) -> Self {
        self.minimum = Some(None);
        self
    }

    /// Sets `number`.
    #[must_use]
    pub fn number(mut self, number: impl Into<String>) -> Self {
        self.number = Some(Some(number.into()));
        self
    }

    /// Sends `number` as `null`, clearing it.
    #[must_use]
    pub fn clear_number(mut self) -> Self {
        self.number = Some(None);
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

    /// Sets `overview`.
    #[must_use]
    pub fn overview(mut self, overview: impl Into<String>) -> Self {
        self.overview = Some(Some(overview.into()));
        self
    }

    /// Sends `overview` as `null`, clearing it.
    #[must_use]
    pub fn clear_overview(mut self) -> Self {
        self.overview = Some(None);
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

    /// Sets `quantities`.
    #[must_use]
    pub fn quantities(
        mut self,
        quantities: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.quantities = Some(quantities.into());
        self
    }

    /// Sets `sections`.
    #[must_use]
    pub fn sections(mut self, sections: impl Into<Vec<QuoteSection>>) -> Self {
        self.sections = Some(sections.into());
        self
    }

    /// Sets `signers`.
    #[must_use]
    pub fn signers(mut self, signers: impl Into<QuoteSigners>) -> Self {
        self.signers = Some(signers.into());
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

    /// Sets `terms`.
    #[must_use]
    pub fn terms(mut self, terms: impl Into<String>) -> Self {
        self.terms = Some(Some(terms.into()));
        self
    }

    /// Sends `terms` as `null`, clearing it.
    #[must_use]
    pub fn clear_terms(mut self) -> Self {
        self.terms = Some(None);
        self
    }

    /// Sets `trial`.
    #[must_use]
    pub fn trial(mut self, trial: impl Into<QuoteTrial>) -> Self {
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

    /// Sets `volume_agreement`.
    #[must_use]
    pub fn volume_agreement(mut self, volume_agreement: impl Into<String>) -> Self {
        self.volume_agreement = Some(Some(volume_agreement.into()));
        self
    }

    /// Sends `volume_agreement` as `null`, clearing it.
    #[must_use]
    pub fn clear_volume_agreement(mut self) -> Self {
        self.volume_agreement = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateQuote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activation")?;
        let field_1 = fields.optional("add_ons")?;
        let field_2 = fields.nullable("billing_day_anchor")?;
        let field_3 = fields.optional("charges")?;
        let field_4 = fields.optional("coupons")?;
        let field_5 = fields.optional("create_subscription_on_acceptance")?;
        let field_6 = fields.nullable("currency")?;
        let field_7 = fields.nullable("custom_properties")?;
        let field_8 = fields.required("customer")?;
        let field_9 = fields.nullable("customer_actions")?;
        let field_10 = fields.nullable("end_date")?;
        let field_11 = fields.nullable("expires_at")?;
        let field_12 = fields.nullable("hubspot_deal_id")?;
        let field_13 = fields.nullable("internal_notes")?;
        let field_14 = fields.optional("invoicing")?;
        let field_15 = fields.optional("levels")?;
        let field_16 = fields.nullable("minimum")?;
        let field_17 = fields.nullable("number")?;
        let field_18 = fields.nullable("offer")?;
        let field_19 = fields.nullable("option")?;
        let field_20 = fields.nullable("overview")?;
        let field_21 = fields.nullable("payment_methods")?;
        let field_22 = fields.nullable("phases")?;
        let field_23 = fields.required("plan")?;
        let field_24 = fields.optional("quantities")?;
        let field_25 = fields.optional("sections")?;
        let field_26 = fields.optional("signers")?;
        let field_27 = fields.nullable("start_date")?;
        let field_28 = fields.nullable("term")?;
        let field_29 = fields.nullable("terms")?;
        let field_30 = fields.nullable("trial")?;
        let field_31 = fields.nullable("version")?;
        let field_32 = fields.nullable("volume_agreement")?;
        let rest = fields.rest()?;
        Ok(Self {
            activation: field_0,
            add_ons: field_1,
            billing_day_anchor: field_2,
            charges: field_3,
            coupons: field_4,
            create_subscription_on_acceptance: field_5,
            currency: field_6,
            custom_properties: field_7,
            customer: field_8,
            customer_actions: field_9,
            end_date: field_10,
            expires_at: field_11,
            hubspot_deal_id: field_12,
            internal_notes: field_13,
            invoicing: field_14,
            levels: field_15,
            minimum: field_16,
            number: field_17,
            offer: field_18,
            option: field_19,
            overview: field_20,
            payment_methods: field_21,
            phases: field_22,
            plan: field_23,
            quantities: field_24,
            sections: field_25,
            signers: field_26,
            start_date: field_27,
            term: field_28,
            terms: field_29,
            trial: field_30,
            version: field_31,
            volume_agreement: field_32,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateQuote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activation", &self.activation)?;
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "charges", &self.charges)?;
        crate::models::codec::put_some(out, "coupons", &self.coupons)?;
        crate::models::codec::put_some(
            out,
            "create_subscription_on_acceptance",
            &self.create_subscription_on_acceptance,
        )?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "customer_actions", &self.customer_actions)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "hubspot_deal_id", &self.hubspot_deal_id)?;
        crate::models::codec::put_some(out, "internal_notes", &self.internal_notes)?;
        crate::models::codec::put_some(out, "invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "levels", &self.levels)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "number", &self.number)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(out, "overview", &self.overview)?;
        crate::models::codec::put_some(out, "payment_methods", &self.payment_methods)?;
        crate::models::codec::put_some(out, "phases", &self.phases)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "quantities", &self.quantities)?;
        crate::models::codec::put_some(out, "sections", &self.sections)?;
        crate::models::codec::put_some(out, "signers", &self.signers)?;
        crate::models::codec::put_some(out, "start_date", &self.start_date)?;
        crate::models::codec::put_some(out, "term", &self.term)?;
        crate::models::codec::put_some(out, "terms", &self.terms)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::put_some(out, "volume_agreement", &self.volume_agreement)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateQuote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateQuote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
