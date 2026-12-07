// this file is @generated
use super::{
    charge::Charge, credit_rule::CreditRule, entitlement::Entitlement, minimum::Minimum,
    plan_option::PlanOption, plan_phase::PlanPhase, quote_term::QuoteTerm,
    version_add_on::VersionAddOn, version_status::VersionStatus,
};

/// A version of a plan: its options, charges, terms and rows. A published version never
/// changes; a change is written in the draft and published as the next version.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanVersion {
    /// The add-ons a subscription to the version may hold.
    pub add_ons: Vec<VersionAddOn>,

    /// How many periods a subscription runs; none: until cancelled.
    pub billing_cycles: Option<i32>,

    /// What the version bills, in the order written, each charge in its canonical composition.
    pub charges: Vec<Charge>,

    /// What usage priced in each credit unit its prices refer to does once the customer's credit
    /// in it runs out. Read only.
    pub credit_rules: Option<Vec<CreditRule>>,

    /// The version's default currency: its minimum's, and what it is shown in first. Unused
    /// for a plan that bills nothing (free, or nothing priced): it is sold in every currency.
    pub currency: String,

    /// The version's rows, canonical.
    pub entitlements: Vec<Entitlement>,

    /// A floor on what a subscription is billed each period; none: no floor.
    pub minimum: Option<Minimum>,

    /// Days an invoice is due after it is issued.
    pub net_terms: i32,

    /// 1 for the first version, counting up.
    pub number: i32,

    /// By position; the first is the default.
    pub options: Vec<PlanOption>,

    /// Its phase template: the price schedule a subscription to it follows from its billing
    /// start, unless its creation states its own phases. Absent when none. Written with
    /// `PUT /plans/{id_or_code}/draft/phases`.
    pub phases: Option<Vec<PlanPhase>>,

    /// Draft, active or superseded.
    pub status: VersionStatus,

    /// Its prices include tax.
    pub tax_inclusive: bool,

    /// The contract term a subscription to it signs, unless its creation states its own. Absent
    /// when none. Written with `PUT /plans/{id_or_code}/draft/term`.
    pub term: Option<QuoteTerm>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanVersion {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<VersionAddOn>,
        charges: Vec<Charge>,
        currency: impl Into<String>,
        entitlements: Vec<Entitlement>,
        net_terms: i32,
        number: i32,
        options: Vec<PlanOption>,
        status: impl Into<VersionStatus>,
        tax_inclusive: bool,
    ) -> Self {
        Self {
            add_ons,
            billing_cycles: None,
            charges,
            credit_rules: None,
            currency: currency.into(),
            entitlements,
            minimum: None,
            net_terms,
            number,
            options,
            phases: None,
            status: status.into(),
            tax_inclusive,
            term: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanVersion {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.optional("billing_cycles")?;
        let field_2 = fields.required("charges")?;
        let field_3 = fields.optional("credit_rules")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.required("entitlements")?;
        let field_6 = fields.optional("minimum")?;
        let field_7 = fields.required("net_terms")?;
        let field_8 = fields.required("number")?;
        let field_9 = fields.required("options")?;
        let field_10 = fields.optional("phases")?;
        let field_11 = fields.required("status")?;
        let field_12 = fields.required("tax_inclusive")?;
        let field_13 = fields.optional("term")?;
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

impl crate::models::codec::Encode for PlanVersion {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "billing_cycles", &self.billing_cycles)?;
        out.put("charges", &self.charges)?;
        crate::models::codec::put_some(out, "credit_rules", &self.credit_rules)?;
        out.put("currency", &self.currency)?;
        out.put("entitlements", &self.entitlements)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        out.put("net_terms", &self.net_terms)?;
        out.put("number", &self.number)?;
        out.put("options", &self.options)?;
        crate::models::codec::put_some(out, "phases", &self.phases)?;
        out.put("status", &self.status)?;
        out.put("tax_inclusive", &self.tax_inclusive)?;
        crate::models::codec::put_some(out, "term", &self.term)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanVersion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanVersion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
