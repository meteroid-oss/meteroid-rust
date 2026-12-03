// this file is @generated
use super::{
    coupon_line_item::CouponLineItem, currency::Currency, customer_details::CustomerDetails,
    customer_id::CustomerId, e_invoicing_status::EInvoicingStatus, invoice_id::InvoiceId,
    invoice_line_item::InvoiceLineItem, invoice_payment_status::InvoicePaymentStatus,
    invoice_status::InvoiceStatus, invoice_type::InvoiceType, subscription_id::SubscriptionId,
    tax_breakdown_item::TaxBreakdownItem, transaction::Transaction,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Invoice {
    pub amount_due: i64,

    /// Paid credit applied after tax, in minor units of the invoice currency: it settles part of
    /// `total` like a payment, and `amount_due` is net of it.
    pub applied_credits: i64,

    /// The period/moment this invoice is about — the subscription period start, or the invoice's
    /// own date for manual/one-off. Stable and always present, distinct from `invoice_date` (the
    /// emission date). Shown as "Invoice date".
    pub billing_period_start: Option<chrono::NaiveDate>,

    /// Debts carried in from earlier invoices (amounts due below the payment providers' minimum
    /// charge, never collected on their own) less the one this invoice carried to a later
    /// invoice, in minor units. Included in `amount_due`:
    /// `amount_due = total + carried_balance - applied_credits - paid`.
    pub carried_balance: Option<i64>,

    /// Set on a cancelled invoice that has been reissued: the corrective invoice replacing it.
    pub child_invoice_id: Option<InvoiceId>,

    pub coupons: Vec<CouponLineItem>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub currency: Currency,

    /// User-defined custom property values, keyed by definition `key`.
    pub custom_properties: serde_json::Value,

    pub customer_details: CustomerDetails,

    pub customer_id: CustomerId,

    pub due_date: Option<chrono::NaiveDate>,

    /// Absent when the invoicing entity had not opted in to e-invoicing.
    pub einvoicing_status: Option<EInvoicingStatus>,

    pub finalized_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: InvoiceId,

    pub invoice_date: chrono::NaiveDate,

    pub invoice_number: String,

    pub invoice_type: InvoiceType,

    pub line_items: Vec<InvoiceLineItem>,

    pub marked_as_uncollectible_at: Option<chrono::DateTime<chrono::Utc>>,

    pub memo: Option<String>,

    pub net_terms: i32,

    pub paid_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Set on a corrective invoice: the cancelled invoice this one replaces
    /// ("cancels and replaces"). The original is credited in full by a credit note.
    pub parent_invoice_id: Option<InvoiceId>,

    /// When a dispute or chargeback first took money still lost on this invoice's payments. The
    /// invoice stays paid; absent when nothing is disputed.
    pub payment_disputed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub payment_status: InvoicePaymentStatus,

    /// Promotional credit applied before tax (credit included with the plan, coupon credit, bonus
    /// credit), in minor units of the invoice currency. Like a discount, it reduces the taxable
    /// amount: `tax_amount` and `total` already exclude it, `subtotal` does not. Unlike
    /// `applied_credits`, which settles part of the `total` after tax.
    pub promotional_credits: Option<i64>,

    pub purchase_order: Option<String>,

    pub reference: Option<String>,

    /// True when the invoice is `PAID` without any payment: finalized credit notes cancelled its
    /// whole total. Nothing was collected, so it books no cash.
    pub settled_by_credit_notes: bool,

    pub status: InvoiceStatus,

    pub subscription_id: Option<SubscriptionId>,

    pub subtotal: i64,

    /// The part of `subtotal` billing no metered usage.
    pub subtotal_recurring: i64,

    pub tax_amount: i64,

    pub tax_breakdown: Vec<TaxBreakdownItem>,

    /// The prices billed were quoted tax-included. Amounts are net regardless: the tax was
    /// carved out of the quoted price, so `total` is that price to the unit.
    pub tax_inclusive: bool,

    pub total: i64,

    pub transactions: Vec<Transaction>,

    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    pub voided_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Invoice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_due: i64,
        applied_credits: i64,
        coupons: Vec<CouponLineItem>,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<Currency>,
        custom_properties: serde_json::Value,
        customer_details: CustomerDetails,
        customer_id: impl Into<CustomerId>,
        id: impl Into<InvoiceId>,
        invoice_date: chrono::NaiveDate,
        invoice_number: impl Into<String>,
        invoice_type: impl Into<InvoiceType>,
        line_items: Vec<InvoiceLineItem>,
        net_terms: i32,
        payment_status: impl Into<InvoicePaymentStatus>,
        settled_by_credit_notes: bool,
        status: impl Into<InvoiceStatus>,
        subtotal: i64,
        subtotal_recurring: i64,
        tax_amount: i64,
        tax_breakdown: Vec<TaxBreakdownItem>,
        tax_inclusive: bool,
        total: i64,
        transactions: Vec<Transaction>,
    ) -> Self {
        Self {
            amount_due,
            applied_credits,
            billing_period_start: None,
            carried_balance: None,
            child_invoice_id: None,
            coupons,
            created_at,
            currency: currency.into(),
            custom_properties,
            customer_details,
            customer_id: customer_id.into(),
            due_date: None,
            einvoicing_status: None,
            finalized_at: None,
            id: id.into(),
            invoice_date,
            invoice_number: invoice_number.into(),
            invoice_type: invoice_type.into(),
            line_items,
            marked_as_uncollectible_at: None,
            memo: None,
            net_terms,
            paid_at: None,
            parent_invoice_id: None,
            payment_disputed_at: None,
            payment_status: payment_status.into(),
            promotional_credits: None,
            purchase_order: None,
            reference: None,
            settled_by_credit_notes,
            status: status.into(),
            subscription_id: None,
            subtotal,
            subtotal_recurring,
            tax_amount,
            tax_breakdown,
            tax_inclusive,
            total,
            transactions,
            updated_at: None,
            voided_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Invoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_due")?;
        let field_1 = fields.required("applied_credits")?;
        let field_2 = fields.optional("billing_period_start")?;
        let field_3 = fields.optional("carried_balance")?;
        let field_4 = fields.optional("child_invoice_id")?;
        let field_5 = fields.required("coupons")?;
        let field_6 = fields.required("created_at")?;
        let field_7 = fields.required("currency")?;
        let field_8 = fields.required("custom_properties")?;
        let field_9 = fields.required("customer_details")?;
        let field_10 = fields.required("customer_id")?;
        let field_11 = fields.optional("due_date")?;
        let field_12 = fields.optional("einvoicing_status")?;
        let field_13 = fields.optional("finalized_at")?;
        let field_14 = fields.required("id")?;
        let field_15 = fields.required("invoice_date")?;
        let field_16 = fields.required("invoice_number")?;
        let field_17 = fields.required("invoice_type")?;
        let field_18 = fields.required("line_items")?;
        let field_19 = fields.optional("marked_as_uncollectible_at")?;
        let field_20 = fields.optional("memo")?;
        let field_21 = fields.required("net_terms")?;
        let field_22 = fields.optional("paid_at")?;
        let field_23 = fields.optional("parent_invoice_id")?;
        let field_24 = fields.optional("payment_disputed_at")?;
        let field_25 = fields.required("payment_status")?;
        let field_26 = fields.optional("promotional_credits")?;
        let field_27 = fields.optional("purchase_order")?;
        let field_28 = fields.optional("reference")?;
        let field_29 = fields.required("settled_by_credit_notes")?;
        let field_30 = fields.required("status")?;
        let field_31 = fields.optional("subscription_id")?;
        let field_32 = fields.required("subtotal")?;
        let field_33 = fields.required("subtotal_recurring")?;
        let field_34 = fields.required("tax_amount")?;
        let field_35 = fields.required("tax_breakdown")?;
        let field_36 = fields.required("tax_inclusive")?;
        let field_37 = fields.required("total")?;
        let field_38 = fields.required("transactions")?;
        let field_39 = fields.optional("updated_at")?;
        let field_40 = fields.optional("voided_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_due: field_0,
            applied_credits: field_1,
            billing_period_start: field_2,
            carried_balance: field_3,
            child_invoice_id: field_4,
            coupons: field_5,
            created_at: field_6,
            currency: field_7,
            custom_properties: field_8,
            customer_details: field_9,
            customer_id: field_10,
            due_date: field_11,
            einvoicing_status: field_12,
            finalized_at: field_13,
            id: field_14,
            invoice_date: field_15,
            invoice_number: field_16,
            invoice_type: field_17,
            line_items: field_18,
            marked_as_uncollectible_at: field_19,
            memo: field_20,
            net_terms: field_21,
            paid_at: field_22,
            parent_invoice_id: field_23,
            payment_disputed_at: field_24,
            payment_status: field_25,
            promotional_credits: field_26,
            purchase_order: field_27,
            reference: field_28,
            settled_by_credit_notes: field_29,
            status: field_30,
            subscription_id: field_31,
            subtotal: field_32,
            subtotal_recurring: field_33,
            tax_amount: field_34,
            tax_breakdown: field_35,
            tax_inclusive: field_36,
            total: field_37,
            transactions: field_38,
            updated_at: field_39,
            voided_at: field_40,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Invoice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_due", &self.amount_due)?;
        out.put("applied_credits", &self.applied_credits)?;
        crate::models::codec::put_some(out, "billing_period_start", &self.billing_period_start)?;
        crate::models::codec::put_some(out, "carried_balance", &self.carried_balance)?;
        crate::models::codec::put_some(out, "child_invoice_id", &self.child_invoice_id)?;
        out.put("coupons", &self.coupons)?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer_details", &self.customer_details)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "due_date", &self.due_date)?;
        crate::models::codec::put_some(out, "einvoicing_status", &self.einvoicing_status)?;
        crate::models::codec::put_some(out, "finalized_at", &self.finalized_at)?;
        out.put("id", &self.id)?;
        out.put("invoice_date", &self.invoice_date)?;
        out.put("invoice_number", &self.invoice_number)?;
        out.put("invoice_type", &self.invoice_type)?;
        out.put("line_items", &self.line_items)?;
        crate::models::codec::put_some(
            out,
            "marked_as_uncollectible_at",
            &self.marked_as_uncollectible_at,
        )?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "paid_at", &self.paid_at)?;
        crate::models::codec::put_some(out, "parent_invoice_id", &self.parent_invoice_id)?;
        crate::models::codec::put_some(out, "payment_disputed_at", &self.payment_disputed_at)?;
        out.put("payment_status", &self.payment_status)?;
        crate::models::codec::put_some(out, "promotional_credits", &self.promotional_credits)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        out.put("settled_by_credit_notes", &self.settled_by_credit_notes)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        out.put("subtotal", &self.subtotal)?;
        out.put("subtotal_recurring", &self.subtotal_recurring)?;
        out.put("tax_amount", &self.tax_amount)?;
        out.put("tax_breakdown", &self.tax_breakdown)?;
        out.put("tax_inclusive", &self.tax_inclusive)?;
        out.put("total", &self.total)?;
        out.put("transactions", &self.transactions)?;
        crate::models::codec::put_some(out, "updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "voided_at", &self.voided_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Invoice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Invoice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
