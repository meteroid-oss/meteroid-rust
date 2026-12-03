// this file is @generated
use super::{
    billing_config::BillingConfig, credit_exhausted_rule::CreditExhaustedRule,
    entitlement_spec_request::EntitlementSpecRequest,
    minimum_commitment_input::MinimumCommitmentInput, plan_add_on_input::PlanAddOnInput,
    plan_status_enum::PlanStatusEnum, price_component_input::PriceComponentInput,
    trial_config::TrialConfig,
};

#[derive(Clone, Debug, PartialEq)]
pub struct ReplacePlanRequest {
    pub add_ons: Option<Vec<PlanAddOnInput>>,

    pub billing: Option<Option<BillingConfig>>,

    pub components: Vec<PriceComponentInput>,

    /// What usage does once the credit it draws on runs out. Omitted, the version takes the
    /// default when it is published: `pause` when it grants credit or prices usage in a credit
    /// unit, `invoice` otherwise.
    pub credit_exhausted_rule: Option<Option<CreditExhaustedRule>>,

    pub currency: String,

    pub description: Option<Option<String>>,

    /// Entitlements to attach to this plan's version. Replacing a published plan creates a
    /// new version, and entitlements belong to a version, so passing them here keeps them
    /// attached to whichever version the call produces.
    pub entitlements: Option<Vec<EntitlementSpecRequest>>,

    /// Optional plan-level period minimum commitment. Component scope must reference names
    /// that exist in `components` (matched by name, not by ID, since component IDs are
    /// assigned by the server). Use `MinimumCommitmentInput` so the client can express
    /// scope by component name.
    pub minimum_commitment: Option<Option<MinimumCommitmentInput>>,

    pub name: String,

    pub status: Option<Option<PlanStatusEnum>>,

    /// The plan's amounts are quoted tax-included ("9.99 incl. VAT"): tax is carved out of
    /// them at invoice time instead of being added on top, so the customer pays the quoted
    /// price whatever rate applies. A customer who bears no tax (reverse charge, exempt,
    /// export) still pays it in full. Defaults to `false`.
    pub tax_inclusive: Option<bool>,

    pub trial: Option<Option<TrialConfig>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ReplacePlanRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        components: Vec<PriceComponentInput>,
        currency: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            add_ons: None,
            billing: None,
            components,
            credit_exhausted_rule: None,
            currency: currency.into(),
            description: None,
            entitlements: None,
            minimum_commitment: None,
            name: name.into(),
            status: None,
            tax_inclusive: None,
            trial: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<PlanAddOnInput>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `billing`.
    #[must_use]
    pub fn billing(mut self, billing: impl Into<BillingConfig>) -> Self {
        self.billing = Some(Some(billing.into()));
        self
    }

    /// Sends `billing` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing(mut self) -> Self {
        self.billing = Some(None);
        self
    }

    /// Sets `credit_exhausted_rule`.
    #[must_use]
    pub fn credit_exhausted_rule(
        mut self,
        credit_exhausted_rule: impl Into<CreditExhaustedRule>,
    ) -> Self {
        self.credit_exhausted_rule = Some(Some(credit_exhausted_rule.into()));
        self
    }

    /// Sends `credit_exhausted_rule` as `null`, clearing it.
    #[must_use]
    pub fn clear_credit_exhausted_rule(mut self) -> Self {
        self.credit_exhausted_rule = Some(None);
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `entitlements`.
    #[must_use]
    pub fn entitlements(mut self, entitlements: impl Into<Vec<EntitlementSpecRequest>>) -> Self {
        self.entitlements = Some(entitlements.into());
        self
    }

    /// Sets `minimum_commitment`.
    #[must_use]
    pub fn minimum_commitment(
        mut self,
        minimum_commitment: impl Into<MinimumCommitmentInput>,
    ) -> Self {
        self.minimum_commitment = Some(Some(minimum_commitment.into()));
        self
    }

    /// Sends `minimum_commitment` as `null`, clearing it.
    #[must_use]
    pub fn clear_minimum_commitment(mut self) -> Self {
        self.minimum_commitment = Some(None);
        self
    }

    /// Sets `status`.
    #[must_use]
    pub fn status(mut self, status: impl Into<PlanStatusEnum>) -> Self {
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

    /// Sets `trial`.
    #[must_use]
    pub fn trial(mut self, trial: impl Into<TrialConfig>) -> Self {
        self.trial = Some(Some(trial.into()));
        self
    }

    /// Sends `trial` as `null`, clearing it.
    #[must_use]
    pub fn clear_trial(mut self) -> Self {
        self.trial = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ReplacePlanRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.nullable("billing")?;
        let field_2 = fields.required("components")?;
        let field_3 = fields.nullable("credit_exhausted_rule")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.nullable("description")?;
        let field_6 = fields.optional("entitlements")?;
        let field_7 = fields.nullable("minimum_commitment")?;
        let field_8 = fields.required("name")?;
        let field_9 = fields.nullable("status")?;
        let field_10 = fields.optional("tax_inclusive")?;
        let field_11 = fields.nullable("trial")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            billing: field_1,
            components: field_2,
            credit_exhausted_rule: field_3,
            currency: field_4,
            description: field_5,
            entitlements: field_6,
            minimum_commitment: field_7,
            name: field_8,
            status: field_9,
            tax_inclusive: field_10,
            trial: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ReplacePlanRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "billing", &self.billing)?;
        out.put("components", &self.components)?;
        crate::models::codec::put_some(out, "credit_exhausted_rule", &self.credit_exhausted_rule)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        crate::models::codec::put_some(out, "minimum_commitment", &self.minimum_commitment)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "status", &self.status)?;
        crate::models::codec::put_some(out, "tax_inclusive", &self.tax_inclusive)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ReplacePlanRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ReplacePlanRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
