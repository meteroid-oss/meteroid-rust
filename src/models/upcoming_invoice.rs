// this file is @generated
use super::{
    billed_first::BilledFirst, document_coupon::DocumentCoupon, document_line::DocumentLine,
    document_tax::DocumentTax, plan_ref::PlanRef, subscription_ref::SubscriptionRef,
    upcoming_credit::UpcomingCredit, upcoming_invoice_change::UpcomingInvoiceChange,
};

/// A subscription's next invoice as it would be issued today: its fixed charges for the next
/// period, the usage of the current one so far, the changes scheduled by its date, and the credit
/// it would draw once every invoice billed before it drew its own. Amounts in minor units.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UpcomingInvoice {
    /// What is left to pay once credit applies.
    pub amount_due: i64,

    /// Credit drawn on the taxed total.
    pub applied_credits: i64,

    /// The pending invoices billed first that draw on the same credit.
    pub billed_first: Option<Vec<BilledFirst>>,

    /// What it settles besides a renewal; absent for a plain renewal.
    pub change: Option<UpcomingInvoiceChange>,

    pub coupons: Option<Vec<DocumentCoupon>>,

    /// The credit is shared with other pending invoices, so the amounts after it are estimates.
    pub credit_estimate_shared: bool,

    /// The credit drawn, by kind, in draw order.
    pub credits: Vec<UpcomingCredit>,

    /// ISO 4217.
    pub currency: String,

    /// What discounts and coupons take off.
    pub discount: i64,

    /// `finalized_on` plus `net_terms`.
    pub due_date: chrono::NaiveDate,

    /// When it is finalized, issued and dated (and charged, when charged automatically):
    /// `invoice_date` plus the invoicing entity's grace period (24 hours unless set otherwise),
    /// which leaves time for late usage events.
    pub finalized_on: chrono::NaiveDate,

    /// The boundary it bills at: the current period's end, or the end date of a final invoice
    /// (`change: ends`). The invoice is issued, and dated, on `finalized_on`.
    pub invoice_date: chrono::NaiveDate,

    /// False when nothing will be invoiced: a subscription that never activated ends without one.
    pub invoiced: bool,

    pub lines: Vec<DocumentLine>,

    pub net_terms: i32,

    /// The plan a scheduled plan change moves to.
    pub new_plan: Option<PlanRef>,

    /// The day after the last its lines bill, exclusive.
    pub period_end: chrono::NaiveDate,

    /// The first day its lines bill, as on the invoice it becomes: a fee billed in advance bills
    /// the next period, usage the current one. The current period's start when it bills no days.
    pub period_start: chrono::NaiveDate,

    /// The plan the subscription is on now.
    pub plan: PlanRef,

    /// Promotional credit drawn before tax.
    pub promotional_credits: i64,

    pub subscription: SubscriptionRef,

    /// The lines' total before discounts, credit and tax.
    pub subtotal: i64,

    pub tax: i64,

    pub taxes: Option<Vec<DocumentTax>>,

    /// The total, tax included.
    pub total: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpcomingInvoice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_due: i64,
        applied_credits: i64,
        credit_estimate_shared: bool,
        credits: Vec<UpcomingCredit>,
        currency: impl Into<String>,
        discount: i64,
        due_date: chrono::NaiveDate,
        finalized_on: chrono::NaiveDate,
        invoice_date: chrono::NaiveDate,
        invoiced: bool,
        lines: Vec<DocumentLine>,
        net_terms: i32,
        period_end: chrono::NaiveDate,
        period_start: chrono::NaiveDate,
        plan: PlanRef,
        promotional_credits: i64,
        subscription: SubscriptionRef,
        subtotal: i64,
        tax: i64,
        total: i64,
    ) -> Self {
        Self {
            amount_due,
            applied_credits,
            billed_first: None,
            change: None,
            coupons: None,
            credit_estimate_shared,
            credits,
            currency: currency.into(),
            discount,
            due_date,
            finalized_on,
            invoice_date,
            invoiced,
            lines,
            net_terms,
            new_plan: None,
            period_end,
            period_start,
            plan,
            promotional_credits,
            subscription,
            subtotal,
            tax,
            taxes: None,
            total,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UpcomingInvoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_due")?;
        let field_1 = fields.required("applied_credits")?;
        let field_2 = fields.optional("billed_first")?;
        let field_3 = fields.optional("change")?;
        let field_4 = fields.optional("coupons")?;
        let field_5 = fields.required("credit_estimate_shared")?;
        let field_6 = fields.required("credits")?;
        let field_7 = fields.required("currency")?;
        let field_8 = fields.required("discount")?;
        let field_9 = fields.required("due_date")?;
        let field_10 = fields.required("finalized_on")?;
        let field_11 = fields.required("invoice_date")?;
        let field_12 = fields.required("invoiced")?;
        let field_13 = fields.required("lines")?;
        let field_14 = fields.required("net_terms")?;
        let field_15 = fields.optional("new_plan")?;
        let field_16 = fields.required("period_end")?;
        let field_17 = fields.required("period_start")?;
        let field_18 = fields.required("plan")?;
        let field_19 = fields.required("promotional_credits")?;
        let field_20 = fields.required("subscription")?;
        let field_21 = fields.required("subtotal")?;
        let field_22 = fields.required("tax")?;
        let field_23 = fields.optional("taxes")?;
        let field_24 = fields.required("total")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_due: field_0,
            applied_credits: field_1,
            billed_first: field_2,
            change: field_3,
            coupons: field_4,
            credit_estimate_shared: field_5,
            credits: field_6,
            currency: field_7,
            discount: field_8,
            due_date: field_9,
            finalized_on: field_10,
            invoice_date: field_11,
            invoiced: field_12,
            lines: field_13,
            net_terms: field_14,
            new_plan: field_15,
            period_end: field_16,
            period_start: field_17,
            plan: field_18,
            promotional_credits: field_19,
            subscription: field_20,
            subtotal: field_21,
            tax: field_22,
            taxes: field_23,
            total: field_24,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpcomingInvoice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_due", &self.amount_due)?;
        out.put("applied_credits", &self.applied_credits)?;
        crate::models::codec::put_some(out, "billed_first", &self.billed_first)?;
        crate::models::codec::put_some(out, "change", &self.change)?;
        crate::models::codec::put_some(out, "coupons", &self.coupons)?;
        out.put("credit_estimate_shared", &self.credit_estimate_shared)?;
        out.put("credits", &self.credits)?;
        out.put("currency", &self.currency)?;
        out.put("discount", &self.discount)?;
        out.put("due_date", &self.due_date)?;
        out.put("finalized_on", &self.finalized_on)?;
        out.put("invoice_date", &self.invoice_date)?;
        out.put("invoiced", &self.invoiced)?;
        out.put("lines", &self.lines)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "new_plan", &self.new_plan)?;
        out.put("period_end", &self.period_end)?;
        out.put("period_start", &self.period_start)?;
        out.put("plan", &self.plan)?;
        out.put("promotional_credits", &self.promotional_credits)?;
        out.put("subscription", &self.subscription)?;
        out.put("subtotal", &self.subtotal)?;
        out.put("tax", &self.tax)?;
        crate::models::codec::put_some(out, "taxes", &self.taxes)?;
        out.put("total", &self.total)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpcomingInvoice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpcomingInvoice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
