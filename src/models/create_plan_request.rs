// this file is @generated
use super::{
    billing_config::BillingConfig, credit_exhausted_rule::CreditExhaustedRule,
    entitlement_spec_request::EntitlementSpecRequest, plan_add_on_input::PlanAddOnInput,
    plan_status_enum::PlanStatusEnum, plan_type_enum::PlanTypeEnum,
    price_component_input::PriceComponentInput, product_family_id::ProductFamilyId,
    resource_type_id::ResourceTypeId, trial_config::TrialConfig,
};

#[derive(Clone, Debug, PartialEq)]
pub struct CreatePlanRequest {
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

    pub name: String,

    pub plan_type: PlanTypeEnum,

    pub product_family_id: ProductFamilyId,

    pub self_service_rank: Option<Option<i32>>,

    /// The resource type its subscriptions are for; omit for the customer.
    pub sold_for_resource_type_id: Option<Option<ResourceTypeId>>,

    pub status: PlanStatusEnum,

    /// The plan's amounts are quoted tax-included ("9.99 incl. VAT"): tax is carved out of
    /// them at invoice time instead of being added on top, so the customer pays the quoted
    /// price whatever rate applies. A customer who bears no tax (reverse charge, exempt,
    /// export) still pays it in full. Defaults to `false`.
    pub tax_inclusive: Option<bool>,

    pub trial: Option<Option<TrialConfig>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreatePlanRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        components: Vec<PriceComponentInput>,
        currency: impl Into<String>,
        name: impl Into<String>,
        plan_type: impl Into<PlanTypeEnum>,
        product_family_id: impl Into<ProductFamilyId>,
        status: impl Into<PlanStatusEnum>,
    ) -> Self {
        Self {
            add_ons: None,
            billing: None,
            components,
            credit_exhausted_rule: None,
            currency: currency.into(),
            description: None,
            entitlements: None,
            name: name.into(),
            plan_type: plan_type.into(),
            product_family_id: product_family_id.into(),
            self_service_rank: None,
            sold_for_resource_type_id: None,
            status: status.into(),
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

    /// Sets `self_service_rank`.
    #[must_use]
    pub fn self_service_rank(mut self, self_service_rank: impl Into<i32>) -> Self {
        self.self_service_rank = Some(Some(self_service_rank.into()));
        self
    }

    /// Sends `self_service_rank` as `null`, clearing it.
    #[must_use]
    pub fn clear_self_service_rank(mut self) -> Self {
        self.self_service_rank = Some(None);
        self
    }

    /// Sets `sold_for_resource_type_id`.
    #[must_use]
    pub fn sold_for_resource_type_id(
        mut self,
        sold_for_resource_type_id: impl Into<ResourceTypeId>,
    ) -> Self {
        self.sold_for_resource_type_id = Some(Some(sold_for_resource_type_id.into()));
        self
    }

    /// Sends `sold_for_resource_type_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_sold_for_resource_type_id(mut self) -> Self {
        self.sold_for_resource_type_id = Some(None);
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

impl crate::models::codec::Decode for CreatePlanRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.nullable("billing")?;
        let field_2 = fields.required("components")?;
        let field_3 = fields.nullable("credit_exhausted_rule")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.nullable("description")?;
        let field_6 = fields.optional("entitlements")?;
        let field_7 = fields.required("name")?;
        let field_8 = fields.required("plan_type")?;
        let field_9 = fields.required("product_family_id")?;
        let field_10 = fields.nullable("self_service_rank")?;
        let field_11 = fields.nullable("sold_for_resource_type_id")?;
        let field_12 = fields.required("status")?;
        let field_13 = fields.optional("tax_inclusive")?;
        let field_14 = fields.nullable("trial")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            billing: field_1,
            components: field_2,
            credit_exhausted_rule: field_3,
            currency: field_4,
            description: field_5,
            entitlements: field_6,
            name: field_7,
            plan_type: field_8,
            product_family_id: field_9,
            self_service_rank: field_10,
            sold_for_resource_type_id: field_11,
            status: field_12,
            tax_inclusive: field_13,
            trial: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreatePlanRequest {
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
        out.put("name", &self.name)?;
        out.put("plan_type", &self.plan_type)?;
        out.put("product_family_id", &self.product_family_id)?;
        crate::models::codec::put_some(out, "self_service_rank", &self.self_service_rank)?;
        crate::models::codec::put_some(
            out,
            "sold_for_resource_type_id",
            &self.sold_for_resource_type_id,
        )?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "tax_inclusive", &self.tax_inclusive)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreatePlanRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreatePlanRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
