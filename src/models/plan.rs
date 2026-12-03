// this file is @generated
use super::{
    available_parameters::AvailableParameters, credit_exhausted_rule::CreditExhaustedRule,
    currency::Currency, entitlement::Entitlement, minimum_commitment::MinimumCommitment,
    plan_id::PlanId, plan_option::PlanOption, plan_status_enum::PlanStatusEnum,
    plan_type_enum::PlanTypeEnum, plan_version_id::PlanVersionId, price_component::PriceComponent,
    product_family::ProductFamily, resource_type_id::ResourceTypeId, trial_config::TrialConfig,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Plan {
    pub available_parameters: AvailableParameters,

    pub billing_cycles: Option<i32>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    /// What usage does once the credit it draws on runs out. Absent on a draft whose rule was not
    /// chosen yet: publishing sets the default (`pause` when the version grants credit or prices
    /// usage in a credit unit, `invoice` otherwise).
    pub credit_exhausted_rule: Option<CreditExhaustedRule>,

    pub currency: Currency,

    pub description: Option<String>,

    pub entitlements: Option<Vec<Entitlement>>,

    pub id: PlanId,

    /// Subscriptions to this plan are issued a software license automatically.
    pub issues_license: Option<bool>,

    /// Plan-level minimum commitment. When a billing period's charges in scope, before discounts,
    /// total less than `minimum_commitment.amount`, the invoice that closes the period adds a
    /// "Minimum commitment" true-up line for the difference. A partial period is prorated by day.
    pub minimum_commitment: Option<MinimumCommitment>,

    pub name: String,

    pub net_terms: i32,

    /// What a buyer picks when buying the plan, e.g. "Annual"; the first is the default. Pass an
    /// option's `alias` as `option` when creating a subscription or a checkout session.
    pub options: Option<Vec<PlanOption>>,

    pub period_start_day: Option<i32>,

    pub plan_type: PlanTypeEnum,

    pub price_components: Vec<PriceComponent>,

    pub product_family: ProductFamily,

    pub self_service_rank: Option<i32>,

    /// The resource type its subscriptions are for; absent for the customer. A mismatch at
    /// subscription creation is a warning, never a refusal.
    pub sold_for_resource_type_id: Option<ResourceTypeId>,

    pub status: PlanStatusEnum,

    /// The plan's amounts are quoted tax-included ("9.99 incl. VAT"): tax is carved out of
    /// them at invoice time instead of being added on top, so the customer pays the quoted
    /// price whatever rate applies. A customer who bears no tax (reverse charge, exempt,
    /// export) still pays it in full. Defaults to `false`.
    pub tax_inclusive: bool,

    pub trial: Option<TrialConfig>,

    pub version: i32,

    pub version_id: PlanVersionId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Plan {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        available_parameters: AvailableParameters,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<Currency>,
        id: impl Into<PlanId>,
        name: impl Into<String>,
        net_terms: i32,
        plan_type: impl Into<PlanTypeEnum>,
        price_components: Vec<PriceComponent>,
        product_family: ProductFamily,
        status: impl Into<PlanStatusEnum>,
        tax_inclusive: bool,
        version: i32,
        version_id: impl Into<PlanVersionId>,
    ) -> Self {
        Self {
            available_parameters,
            billing_cycles: None,
            created_at,
            credit_exhausted_rule: None,
            currency: currency.into(),
            description: None,
            entitlements: None,
            id: id.into(),
            issues_license: None,
            minimum_commitment: None,
            name: name.into(),
            net_terms,
            options: None,
            period_start_day: None,
            plan_type: plan_type.into(),
            price_components,
            product_family,
            self_service_rank: None,
            sold_for_resource_type_id: None,
            status: status.into(),
            tax_inclusive,
            trial: None,
            version,
            version_id: version_id.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Plan {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("available_parameters")?;
        let field_1 = fields.optional("billing_cycles")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.optional("credit_exhausted_rule")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.optional("description")?;
        let field_6 = fields.optional("entitlements")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.optional("issues_license")?;
        let field_9 = fields.optional("minimum_commitment")?;
        let field_10 = fields.required("name")?;
        let field_11 = fields.required("net_terms")?;
        let field_12 = fields.optional("options")?;
        let field_13 = fields.optional("period_start_day")?;
        let field_14 = fields.required("plan_type")?;
        let field_15 = fields.required("price_components")?;
        let field_16 = fields.required("product_family")?;
        let field_17 = fields.optional("self_service_rank")?;
        let field_18 = fields.optional("sold_for_resource_type_id")?;
        let field_19 = fields.required("status")?;
        let field_20 = fields.required("tax_inclusive")?;
        let field_21 = fields.optional("trial")?;
        let field_22 = fields.required("version")?;
        let field_23 = fields.required("version_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            available_parameters: field_0,
            billing_cycles: field_1,
            created_at: field_2,
            credit_exhausted_rule: field_3,
            currency: field_4,
            description: field_5,
            entitlements: field_6,
            id: field_7,
            issues_license: field_8,
            minimum_commitment: field_9,
            name: field_10,
            net_terms: field_11,
            options: field_12,
            period_start_day: field_13,
            plan_type: field_14,
            price_components: field_15,
            product_family: field_16,
            self_service_rank: field_17,
            sold_for_resource_type_id: field_18,
            status: field_19,
            tax_inclusive: field_20,
            trial: field_21,
            version: field_22,
            version_id: field_23,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Plan {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("available_parameters", &self.available_parameters)?;
        crate::models::codec::put_some(out, "billing_cycles", &self.billing_cycles)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "credit_exhausted_rule", &self.credit_exhausted_rule)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "issues_license", &self.issues_license)?;
        crate::models::codec::put_some(out, "minimum_commitment", &self.minimum_commitment)?;
        out.put("name", &self.name)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "options", &self.options)?;
        crate::models::codec::put_some(out, "period_start_day", &self.period_start_day)?;
        out.put("plan_type", &self.plan_type)?;
        out.put("price_components", &self.price_components)?;
        out.put("product_family", &self.product_family)?;
        crate::models::codec::put_some(out, "self_service_rank", &self.self_service_rank)?;
        crate::models::codec::put_some(
            out,
            "sold_for_resource_type_id",
            &self.sold_for_resource_type_id,
        )?;
        out.put("status", &self.status)?;
        out.put("tax_inclusive", &self.tax_inclusive)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        out.put("version", &self.version)?;
        out.put("version_id", &self.version_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Plan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Plan {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
