// this file is @generated
use super::{
    charge::Charge, credit_rule::CreditRule, entitlement_input::EntitlementInput, minimum::Minimum,
    option_input::OptionInput, plan_phase::PlanPhase, quote_term::QuoteTerm,
    version_add_on::VersionAddOn, version_status::VersionStatus,
};

/// The full desired state of a draft.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanDraft {
    /// The add-ons a subscription to the version may hold, 100 at most.
    pub add_ons: Option<Vec<VersionAddOn>>,

    /// 1 or more; none: until cancelled.
    pub billing_cycles: Option<Option<i32>>,

    /// What the version bills, 100 charges at most. Each price names an option by alias, or
    /// `*` for every one.
    pub charges: Option<Vec<Charge>>,

    /// Read-only: taken and ignored, so a version read is written back as is.
    pub credit_rules: Option<Option<Vec<CreditRule>>>,

    /// The default currency; the first price's when left out.
    pub currency: Option<Option<String>>,

    /// The version's rows (`set`); left out, those of the version replaced are carried over,
    /// sent (even `[]`) they replace them.
    pub entitlements: Option<Option<Vec<EntitlementInput>>>,

    /// A floor on what a subscription is billed each period, in the version's currency.
    pub minimum: Option<Option<Minimum>>,

    /// Days an invoice is due after it is issued, 0 to 365; 0 when left out.
    pub net_terms: Option<i32>,

    /// The version's own, read-only: taken and ignored, so a version read is written back as is.
    pub number: Option<Option<i32>>,

    /// One "Standard" option when left out; 20 at most.
    pub options: Option<Vec<OptionInput>>,

    /// Taken and ignored, so a version read is written back as is: written with
    /// `PUT …/draft/phases`, and kept from the version the draft replaces.
    pub phases: Option<Option<Vec<PlanPhase>>>,

    /// The version's own, read-only: taken and ignored, so a version read is written back as is.
    pub status: Option<Option<VersionStatus>>,

    /// Its prices include tax; `false` when left out.
    pub tax_inclusive: Option<bool>,

    /// Taken and ignored, so a version read is written back as is: written with
    /// `PUT …/draft/term`, and kept from the version the draft replaces.
    pub term: Option<Option<QuoteTerm>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanDraft {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add_ons: None,
            billing_cycles: None,
            charges: None,
            credit_rules: None,
            currency: None,
            entitlements: None,
            minimum: None,
            net_terms: None,
            number: None,
            options: None,
            phases: None,
            status: None,
            tax_inclusive: None,
            term: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<VersionAddOn>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `billing_cycles`.
    #[must_use]
    pub fn billing_cycles(mut self, billing_cycles: impl Into<i32>) -> Self {
        self.billing_cycles = Some(Some(billing_cycles.into()));
        self
    }

    /// Sends `billing_cycles` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing_cycles(mut self) -> Self {
        self.billing_cycles = Some(None);
        self
    }

    /// Sets `charges`.
    #[must_use]
    pub fn charges(mut self, charges: impl Into<Vec<Charge>>) -> Self {
        self.charges = Some(charges.into());
        self
    }

    /// Sets `credit_rules`.
    #[must_use]
    pub fn credit_rules(mut self, credit_rules: impl Into<Vec<CreditRule>>) -> Self {
        self.credit_rules = Some(Some(credit_rules.into()));
        self
    }

    /// Sends `credit_rules` as `null`, clearing it.
    #[must_use]
    pub fn clear_credit_rules(mut self) -> Self {
        self.credit_rules = Some(None);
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

    /// Sets `entitlements`.
    #[must_use]
    pub fn entitlements(mut self, entitlements: impl Into<Vec<EntitlementInput>>) -> Self {
        self.entitlements = Some(Some(entitlements.into()));
        self
    }

    /// Sends `entitlements` as `null`, clearing it.
    #[must_use]
    pub fn clear_entitlements(mut self) -> Self {
        self.entitlements = Some(None);
        self
    }

    /// Sets `minimum`.
    #[must_use]
    pub fn minimum(mut self, minimum: impl Into<Minimum>) -> Self {
        self.minimum = Some(Some(minimum.into()));
        self
    }

    /// Sends `minimum` as `null`, clearing it.
    #[must_use]
    pub fn clear_minimum(mut self) -> Self {
        self.minimum = Some(None);
        self
    }

    /// Sets `net_terms`.
    #[must_use]
    pub fn net_terms(mut self, net_terms: impl Into<i32>) -> Self {
        self.net_terms = Some(net_terms.into());
        self
    }

    /// Sets `number`.
    #[must_use]
    pub fn number(mut self, number: impl Into<i32>) -> Self {
        self.number = Some(Some(number.into()));
        self
    }

    /// Sends `number` as `null`, clearing it.
    #[must_use]
    pub fn clear_number(mut self) -> Self {
        self.number = Some(None);
        self
    }

    /// Sets `options`.
    #[must_use]
    pub fn options(mut self, options: impl Into<Vec<OptionInput>>) -> Self {
        self.options = Some(options.into());
        self
    }

    /// Sets `phases`.
    #[must_use]
    pub fn phases(mut self, phases: impl Into<Vec<PlanPhase>>) -> Self {
        self.phases = Some(Some(phases.into()));
        self
    }

    /// Sends `phases` as `null`, clearing it.
    #[must_use]
    pub fn clear_phases(mut self) -> Self {
        self.phases = Some(None);
        self
    }

    /// Sets `status`.
    #[must_use]
    pub fn status(mut self, status: impl Into<VersionStatus>) -> Self {
        self.status = Some(Some(status.into()));
        self
    }

    /// Sends `status` as `null`, clearing it.
    #[must_use]
    pub fn clear_status(mut self) -> Self {
        self.status = Some(None);
        self
    }

    /// Sets `tax_inclusive`.
    #[must_use]
    pub fn tax_inclusive(mut self, tax_inclusive: impl Into<bool>) -> Self {
        self.tax_inclusive = Some(tax_inclusive.into());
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
}

impl crate::models::codec::Decode for PlanDraft {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.nullable("billing_cycles")?;
        let field_2 = fields.optional("charges")?;
        let field_3 = fields.nullable("credit_rules")?;
        let field_4 = fields.nullable("currency")?;
        let field_5 = fields.nullable("entitlements")?;
        let field_6 = fields.nullable("minimum")?;
        let field_7 = fields.optional("net_terms")?;
        let field_8 = fields.nullable("number")?;
        let field_9 = fields.optional("options")?;
        let field_10 = fields.nullable("phases")?;
        let field_11 = fields.nullable("status")?;
        let field_12 = fields.optional("tax_inclusive")?;
        let field_13 = fields.nullable("term")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            billing_cycles: field_1,
            charges: field_2,
            credit_rules: field_3,
            currency: field_4,
            entitlements: field_5,
            minimum: field_6,
            net_terms: field_7,
            number: field_8,
            options: field_9,
            phases: field_10,
            status: field_11,
            tax_inclusive: field_12,
            term: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanDraft {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "billing_cycles", &self.billing_cycles)?;
        crate::models::codec::put_some(out, "charges", &self.charges)?;
        crate::models::codec::put_some(out, "credit_rules", &self.credit_rules)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "number", &self.number)?;
        crate::models::codec::put_some(out, "options", &self.options)?;
        crate::models::codec::put_some(out, "phases", &self.phases)?;
        crate::models::codec::put_some(out, "status", &self.status)?;
        crate::models::codec::put_some(out, "tax_inclusive", &self.tax_inclusive)?;
        crate::models::codec::put_some(out, "term", &self.term)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanDraft {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanDraft {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
