// this file is @generated
use super::{
    activation::Activation, applied_coupon::AppliedCoupon, cadence::Cadence,
    cancellation::Cancellation, contract_charge::ContractCharge, current_period::CurrentPeriod,
    customer_ref::CustomerRef, dates::Dates, entitlement::Entitlement, invoicing::Invoicing,
    minimum::Minimum, money::Money, payment_methods::PaymentMethods, plan_ref::PlanRef,
    quantity_state::QuantityState, resource_ref::ResourceRef, scheduled_change::ScheduledChange,
    subscribed_add_on::SubscribedAddOn, subscription_charge::SubscriptionCharge,
    subscription_checkout::SubscriptionCheckout, subscription_grant::SubscriptionGrant,
    subscription_id::SubscriptionId, subscription_portal::SubscriptionPortal,
    subscription_status::SubscriptionStatus, subscription_trial::SubscriptionTrial,
};

/// A subscription read whole.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Subscription {
    /// What starts it.
    pub activation: Activation,

    /// The day of the month its periods start on, 1 to 31 (a shorter month starts its period on
    /// its last day).
    pub billing_day_anchor: i32,

    /// How often it renews.
    pub cadence: Cadence,

    /// When it was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// What it is billed in (ISO 4217). A subscription billing nothing follows its customer's
    /// currency until it bills (`currency_provisional`).
    pub currency: String,

    /// Its currency follows its customer's: it bills nothing yet, and the first money it bills
    /// fixes it (ADR-0028).
    pub currency_provisional: bool,

    /// The billing period it is in.
    pub current_period: CurrentPeriod,

    /// Values of the tenant's subscription properties, by key.
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,

    /// The customer billed.
    pub customer: CustomerRef,

    /// Its start, end, billing start, activation and ending.
    pub dates: Dates,

    /// The integrator's own id, unique per tenant; paths take it in place of the id.
    pub external_id: Option<String>,

    /// What the offers applied to it give: each grant with its window, where it came from and
    /// what it wrote.
    pub grants: Vec<SubscriptionGrant>,

    /// The subscription's id, `sub_…`.
    pub id: SubscriptionId,

    /// How it is invoiced.
    pub invoicing: Invoicing,

    /// Monthly recurring revenue, tax excluded.
    pub mrr: Money,

    /// How its invoices are paid; absent: as its invoicing entity offers.
    pub payment_methods: Option<PaymentMethods>,

    /// The plan, with the version and option it is on.
    pub plan: PlanRef,

    /// The stored resource it is for (a workspace, a project), fixed once active: it bills the
    /// metrics attributed to that resource's type, for the events carrying its key value. Absent:
    /// the whole customer.
    pub resource: Option<ResourceRef>,

    /// Where it is in its life.
    pub status: SubscriptionStatus,

    /// Its prices are quoted tax included (its plan version's, when it was created).
    pub tax_inclusive: bool,

    /// Its trial; absent when it has none.
    pub trial: Option<SubscriptionTrial>,

    /// When it, or anything read of it, last changed.
    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// The add-ons it holds.
    pub add_ons: Vec<SubscribedAddOn>,

    /// The cancellation waiting for its date; absent when none is scheduled.
    pub cancellation: Option<Cancellation>,

    /// The charges it bills: its plan's, its add-ons' and those added to it.
    pub charges: Vec<SubscriptionCharge>,

    /// Answered by `POST /subscriptions` with `activation: on_checkout`: the checkout session
    /// the customer pays on, which activates it. Absent otherwise.
    pub checkout_session: Option<SubscriptionCheckout>,

    /// What its contract bills once, apart from its charges: an early-termination fee, a
    /// milestone of its payment schedule billed or billed by its ending. Absent when none.
    pub contract_charges: Option<Vec<ContractCharge>>,

    /// The codes redeemed on it, oldest first: a code's own discount, or the offer it gives.
    pub coupons: Vec<AppliedCoupon>,

    /// Its own entitlement rows, the subscription tier (`set` only).
    pub entitlement_overrides: Vec<Entitlement>,

    /// The level of each usage-levels charge, by product code, as the usage it includes:
    /// `{"api": "10000"}`, its free level too (whose charge reads as an allowance, a `usage`
    /// charge with `included` and its overage price).
    pub levels: std::collections::HashMap<String, rust_decimal::Decimal>,

    /// With `metric_not_attributed`: the codes of the metrics it prices that are not attributed
    /// to its resource's type, so it bills none of their usage.
    pub metrics_not_attributed: Vec<String>,

    /// The floor on what it is billed each period; absent when it has none.
    pub minimum: Option<Minimum>,

    /// How the customer portal treats it: its own portal policy and the actions it sets over the
    /// policy it follows.
    pub portal: Option<SubscriptionPortal>,

    /// The managed quantities it holds (seats), by code.
    pub quantities: std::collections::HashMap<String, QuantityState>,

    /// The changes waiting for their date, soonest first.
    pub schedule: Vec<ScheduledChange>,

    /// Read whole, what it is sold with as it stands: `plan_sold_for_mismatch` (the plan is sold
    /// for another resource type than the subscription's resource, or for the customer),
    /// `metric_not_attributed` (its resource never bills some metrics it prices).
    pub warnings: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Subscription {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        activation: impl Into<Activation>,
        billing_day_anchor: i32,
        cadence: impl Into<Cadence>,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        currency_provisional: bool,
        current_period: CurrentPeriod,
        custom_properties: std::collections::HashMap<String, serde_json::Value>,
        customer: CustomerRef,
        dates: Dates,
        grants: Vec<SubscriptionGrant>,
        id: impl Into<SubscriptionId>,
        invoicing: Invoicing,
        mrr: Money,
        plan: PlanRef,
        status: impl Into<SubscriptionStatus>,
        tax_inclusive: bool,
        updated_at: chrono::DateTime<chrono::Utc>,
        add_ons: Vec<SubscribedAddOn>,
        charges: Vec<SubscriptionCharge>,
        coupons: Vec<AppliedCoupon>,
        entitlement_overrides: Vec<Entitlement>,
        levels: std::collections::HashMap<String, rust_decimal::Decimal>,
        metrics_not_attributed: Vec<String>,
        quantities: std::collections::HashMap<String, QuantityState>,
        schedule: Vec<ScheduledChange>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            activation: activation.into(),
            billing_day_anchor,
            cadence: cadence.into(),
            created_at,
            currency: currency.into(),
            currency_provisional,
            current_period,
            custom_properties,
            customer,
            dates,
            external_id: None,
            grants,
            id: id.into(),
            invoicing,
            mrr,
            payment_methods: None,
            plan,
            resource: None,
            status: status.into(),
            tax_inclusive,
            trial: None,
            updated_at,
            add_ons,
            cancellation: None,
            charges,
            checkout_session: None,
            contract_charges: None,
            coupons,
            entitlement_overrides,
            levels,
            metrics_not_attributed,
            minimum: None,
            portal: None,
            quantities,
            schedule,
            warnings,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Subscription {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("activation")?;
        let field_1 = fields.required("billing_day_anchor")?;
        let field_2 = fields.required("cadence")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.required("currency_provisional")?;
        let field_6 = fields.required("current_period")?;
        let field_7 = fields.required("custom_properties")?;
        let field_8 = fields.required("customer")?;
        let field_9 = fields.required("dates")?;
        let field_10 = fields.optional("external_id")?;
        let field_11 = fields.required("grants")?;
        let field_12 = fields.required("id")?;
        let field_13 = fields.required("invoicing")?;
        let field_14 = fields.required("mrr")?;
        let field_15 = fields.optional("payment_methods")?;
        let field_16 = fields.required("plan")?;
        let field_17 = fields.optional("resource")?;
        let field_18 = fields.required("status")?;
        let field_19 = fields.required("tax_inclusive")?;
        let field_20 = fields.optional("trial")?;
        let field_21 = fields.required("updated_at")?;
        let field_22 = fields.required("add_ons")?;
        let field_23 = fields.optional("cancellation")?;
        let field_24 = fields.required("charges")?;
        let field_25 = fields.optional("checkout_session")?;
        let field_26 = fields.optional("contract_charges")?;
        let field_27 = fields.required("coupons")?;
        let field_28 = fields.required("entitlement_overrides")?;
        let field_29 = fields.required("levels")?;
        let field_30 = fields.required("metrics_not_attributed")?;
        let field_31 = fields.optional("minimum")?;
        let field_32 = fields.optional("portal")?;
        let field_33 = fields.required("quantities")?;
        let field_34 = fields.required("schedule")?;
        let field_35 = fields.required("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            activation: field_0,
            billing_day_anchor: field_1,
            cadence: field_2,
            created_at: field_3,
            currency: field_4,
            currency_provisional: field_5,
            current_period: field_6,
            custom_properties: field_7,
            customer: field_8,
            dates: field_9,
            external_id: field_10,
            grants: field_11,
            id: field_12,
            invoicing: field_13,
            mrr: field_14,
            payment_methods: field_15,
            plan: field_16,
            resource: field_17,
            status: field_18,
            tax_inclusive: field_19,
            trial: field_20,
            updated_at: field_21,
            add_ons: field_22,
            cancellation: field_23,
            charges: field_24,
            checkout_session: field_25,
            contract_charges: field_26,
            coupons: field_27,
            entitlement_overrides: field_28,
            levels: field_29,
            metrics_not_attributed: field_30,
            minimum: field_31,
            portal: field_32,
            quantities: field_33,
            schedule: field_34,
            warnings: field_35,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Subscription {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("activation", &self.activation)?;
        out.put("billing_day_anchor", &self.billing_day_anchor)?;
        out.put("cadence", &self.cadence)?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("currency_provisional", &self.currency_provisional)?;
        out.put("current_period", &self.current_period)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        out.put("dates", &self.dates)?;
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        out.put("grants", &self.grants)?;
        out.put("id", &self.id)?;
        out.put("invoicing", &self.invoicing)?;
        out.put("mrr", &self.mrr)?;
        crate::models::codec::put_some(out, "payment_methods", &self.payment_methods)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        out.put("status", &self.status)?;
        out.put("tax_inclusive", &self.tax_inclusive)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        out.put("updated_at", &self.updated_at)?;
        out.put("add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "cancellation", &self.cancellation)?;
        out.put("charges", &self.charges)?;
        crate::models::codec::put_some(out, "checkout_session", &self.checkout_session)?;
        crate::models::codec::put_some(out, "contract_charges", &self.contract_charges)?;
        out.put("coupons", &self.coupons)?;
        out.put("entitlement_overrides", &self.entitlement_overrides)?;
        out.put("levels", &self.levels)?;
        out.put("metrics_not_attributed", &self.metrics_not_attributed)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "portal", &self.portal)?;
        out.put("quantities", &self.quantities)?;
        out.put("schedule", &self.schedule)?;
        out.put("warnings", &self.warnings)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Subscription {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Subscription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
