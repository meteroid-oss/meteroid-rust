// this file is @generated
use super::{
    activation::Activation, conversion_error::ConversionError, coupon_ref::CouponRef,
    customer_actions::CustomerActions, customer_ref::CustomerRef, minimum::Minimum,
    payment_methods::PaymentMethods, plan_ref::PlanRef, quote_approval::QuoteApproval,
    quote_charge::QuoteCharge, quote_id::QuoteId, quote_invoicing::QuoteInvoicing,
    quote_offer_grants::QuoteOfferGrants, quote_phase::QuotePhase, quote_section::QuoteSection,
    quote_signature::QuoteSignature, quote_signers::QuoteSigners, quote_status::QuoteStatus,
    quote_term::QuoteTerm, quote_totals::QuoteTotals, quote_trial::QuoteTrial,
    quoted_add_on::QuotedAddOn, subscription_offer_input::SubscriptionOfferInput,
    subscription_ref::SubscriptionRef, volume_agreement_ref::VolumeAgreementRef,
};

/// A quote. Lists carry what the quote itself holds; `charges`, `add_ons`, `coupons`,
/// `minimum`, `phases`, `term`, `signatures` and `totals` are read on a single one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Quote {
    pub accepted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub activation: Activation,

    pub add_ons: Option<Vec<QuotedAddOn>>,

    pub approval: QuoteApproval,

    pub billing_day_anchor: Option<i32>,

    pub charges: Option<Vec<QuoteCharge>>,

    pub conversion_error: Option<ConversionError>,

    pub converted_at: Option<chrono::DateTime<chrono::Utc>>,

    pub coupons: Option<Vec<CouponRef>>,

    /// Accepted, it converts into its subscription at once.
    pub create_subscription_on_acceptance: bool,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub currency: String,

    /// Values of the tenant's quote properties, by key.
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,

    pub customer: CustomerRef,

    pub customer_actions: CustomerActions,

    pub decline_reason: Option<String>,

    pub declined_at: Option<chrono::DateTime<chrono::Utc>>,

    pub end_date: Option<chrono::NaiveDate>,

    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    pub hubspot_deal_id: Option<String>,

    /// The quote's id, `quo_…`.
    pub id: QuoteId,

    /// Never shown to the customer.
    pub internal_notes: Option<String>,

    pub invoicing: QuoteInvoicing,

    /// The level of each usage-levels charge, by product code, as the usage it includes:
    /// `{"api": "10000"}`.
    pub levels: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    pub minimum: Option<Minimum>,

    pub number: String,

    /// The offer it states, as written: its plan's start offer (`plan`), `none`, or a catalog
    /// offer. Read on a single one.
    pub offer: Option<SubscriptionOfferInput>,

    /// What its offer gives the subscription: frozen when the quote is sent, else as the offer
    /// stands. Absent when it states none; read on a single one.
    pub offer_grants: Option<QuoteOfferGrants>,

    /// Markdown before the pricing.
    pub overview: Option<String>,

    /// How its subscription's invoices are paid; absent: as its invoicing entity offers.
    pub payment_methods: Option<PaymentMethods>,

    /// Its price schedule.
    pub phases: Option<Vec<QuotePhase>>,

    /// The plan, with the version and option it sells.
    pub plan: PlanRef,

    /// The starting count of each managed quantity its seat charges count, by code:
    /// `{"users": "12"}`.
    pub quantities: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    pub sections: Vec<QuoteSection>,

    pub sent_at: Option<chrono::DateTime<chrono::Utc>>,

    pub signatures: Option<Vec<QuoteSignature>>,

    pub signers: QuoteSigners,

    /// The day its subscription starts; the acceptance's when absent.
    pub start_date: Option<chrono::NaiveDate>,

    pub status: QuoteStatus,

    /// The subscription it converted to.
    pub subscription: Option<SubscriptionRef>,

    pub term: Option<QuoteTerm>,

    /// Markdown after the pricing.
    pub terms: Option<String>,

    pub totals: Option<QuoteTotals>,

    pub trial: Option<QuoteTrial>,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// The volume agreement its subscription joins; read on a single one.
    pub volume_agreement: Option<VolumeAgreementRef>,

    /// What its subscription would be accepted with, as created or replaced:
    /// `plan_sold_for_mismatch`, `metric_not_attributed`.
    pub warnings: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Quote {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        activation: impl Into<Activation>,
        approval: impl Into<QuoteApproval>,
        create_subscription_on_acceptance: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        custom_properties: std::collections::HashMap<String, serde_json::Value>,
        customer: CustomerRef,
        customer_actions: CustomerActions,
        id: impl Into<QuoteId>,
        invoicing: QuoteInvoicing,
        number: impl Into<String>,
        plan: PlanRef,
        sections: Vec<QuoteSection>,
        signers: QuoteSigners,
        status: impl Into<QuoteStatus>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            accepted_at: None,
            activation: activation.into(),
            add_ons: None,
            approval: approval.into(),
            billing_day_anchor: None,
            charges: None,
            conversion_error: None,
            converted_at: None,
            coupons: None,
            create_subscription_on_acceptance,
            created_at,
            currency: currency.into(),
            custom_properties,
            customer,
            customer_actions,
            decline_reason: None,
            declined_at: None,
            end_date: None,
            expires_at: None,
            hubspot_deal_id: None,
            id: id.into(),
            internal_notes: None,
            invoicing,
            levels: None,
            minimum: None,
            number: number.into(),
            offer: None,
            offer_grants: None,
            overview: None,
            payment_methods: None,
            phases: None,
            plan,
            quantities: None,
            sections,
            sent_at: None,
            signatures: None,
            signers,
            start_date: None,
            status: status.into(),
            subscription: None,
            term: None,
            terms: None,
            totals: None,
            trial: None,
            updated_at,
            volume_agreement: None,
            warnings: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Quote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("accepted_at")?;
        let field_1 = fields.required("activation")?;
        let field_2 = fields.optional("add_ons")?;
        let field_3 = fields.required("approval")?;
        let field_4 = fields.optional("billing_day_anchor")?;
        let field_5 = fields.optional("charges")?;
        let field_6 = fields.optional("conversion_error")?;
        let field_7 = fields.optional("converted_at")?;
        let field_8 = fields.optional("coupons")?;
        let field_9 = fields.required("create_subscription_on_acceptance")?;
        let field_10 = fields.required("created_at")?;
        let field_11 = fields.required("currency")?;
        let field_12 = fields.required("custom_properties")?;
        let field_13 = fields.required("customer")?;
        let field_14 = fields.required("customer_actions")?;
        let field_15 = fields.optional("decline_reason")?;
        let field_16 = fields.optional("declined_at")?;
        let field_17 = fields.optional("end_date")?;
        let field_18 = fields.optional("expires_at")?;
        let field_19 = fields.optional("hubspot_deal_id")?;
        let field_20 = fields.required("id")?;
        let field_21 = fields.optional("internal_notes")?;
        let field_22 = fields.required("invoicing")?;
        let field_23 = fields.optional("levels")?;
        let field_24 = fields.optional("minimum")?;
        let field_25 = fields.required("number")?;
        let field_26 = fields.optional("offer")?;
        let field_27 = fields.optional("offer_grants")?;
        let field_28 = fields.optional("overview")?;
        let field_29 = fields.optional("payment_methods")?;
        let field_30 = fields.optional("phases")?;
        let field_31 = fields.required("plan")?;
        let field_32 = fields.optional("quantities")?;
        let field_33 = fields.required("sections")?;
        let field_34 = fields.optional("sent_at")?;
        let field_35 = fields.optional("signatures")?;
        let field_36 = fields.required("signers")?;
        let field_37 = fields.optional("start_date")?;
        let field_38 = fields.required("status")?;
        let field_39 = fields.optional("subscription")?;
        let field_40 = fields.optional("term")?;
        let field_41 = fields.optional("terms")?;
        let field_42 = fields.optional("totals")?;
        let field_43 = fields.optional("trial")?;
        let field_44 = fields.required("updated_at")?;
        let field_45 = fields.optional("volume_agreement")?;
        let field_46 = fields.optional("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            accepted_at: field_0,
            activation: field_1,
            add_ons: field_2,
            approval: field_3,
            billing_day_anchor: field_4,
            charges: field_5,
            conversion_error: field_6,
            converted_at: field_7,
            coupons: field_8,
            create_subscription_on_acceptance: field_9,
            created_at: field_10,
            currency: field_11,
            custom_properties: field_12,
            customer: field_13,
            customer_actions: field_14,
            decline_reason: field_15,
            declined_at: field_16,
            end_date: field_17,
            expires_at: field_18,
            hubspot_deal_id: field_19,
            id: field_20,
            internal_notes: field_21,
            invoicing: field_22,
            levels: field_23,
            minimum: field_24,
            number: field_25,
            offer: field_26,
            offer_grants: field_27,
            overview: field_28,
            payment_methods: field_29,
            phases: field_30,
            plan: field_31,
            quantities: field_32,
            sections: field_33,
            sent_at: field_34,
            signatures: field_35,
            signers: field_36,
            start_date: field_37,
            status: field_38,
            subscription: field_39,
            term: field_40,
            terms: field_41,
            totals: field_42,
            trial: field_43,
            updated_at: field_44,
            volume_agreement: field_45,
            warnings: field_46,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Quote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "accepted_at", &self.accepted_at)?;
        out.put("activation", &self.activation)?;
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        out.put("approval", &self.approval)?;
        crate::models::codec::put_some(out, "billing_day_anchor", &self.billing_day_anchor)?;
        crate::models::codec::put_some(out, "charges", &self.charges)?;
        crate::models::codec::put_some(out, "conversion_error", &self.conversion_error)?;
        crate::models::codec::put_some(out, "converted_at", &self.converted_at)?;
        crate::models::codec::put_some(out, "coupons", &self.coupons)?;
        out.put(
            "create_subscription_on_acceptance",
            &self.create_subscription_on_acceptance,
        )?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        out.put("customer_actions", &self.customer_actions)?;
        crate::models::codec::put_some(out, "decline_reason", &self.decline_reason)?;
        crate::models::codec::put_some(out, "declined_at", &self.declined_at)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "hubspot_deal_id", &self.hubspot_deal_id)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "internal_notes", &self.internal_notes)?;
        out.put("invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "levels", &self.levels)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        out.put("number", &self.number)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "offer_grants", &self.offer_grants)?;
        crate::models::codec::put_some(out, "overview", &self.overview)?;
        crate::models::codec::put_some(out, "payment_methods", &self.payment_methods)?;
        crate::models::codec::put_some(out, "phases", &self.phases)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "quantities", &self.quantities)?;
        out.put("sections", &self.sections)?;
        crate::models::codec::put_some(out, "sent_at", &self.sent_at)?;
        crate::models::codec::put_some(out, "signatures", &self.signatures)?;
        out.put("signers", &self.signers)?;
        crate::models::codec::put_some(out, "start_date", &self.start_date)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "term", &self.term)?;
        crate::models::codec::put_some(out, "terms", &self.terms)?;
        crate::models::codec::put_some(out, "totals", &self.totals)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "volume_agreement", &self.volume_agreement)?;
        crate::models::codec::put_some(out, "warnings", &self.warnings)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Quote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Quote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
