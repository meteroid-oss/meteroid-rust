// this file is @generated
use super::{
    credit_note_ref::CreditNoteRef, customer_ref::CustomerRef, document_coupon::DocumentCoupon,
    document_customer::DocumentCustomer, document_files::DocumentFiles,
    document_line::DocumentLine, document_tax::DocumentTax, dunning_status::DunningStatus,
    e_invoicing_status::EInvoicingStatus, invoice_id::InvoiceId, invoice_payment::InvoicePayment,
    invoice_ref::InvoiceRef, invoice_status::InvoiceStatus, invoice_type::InvoiceType,
    payment_status::PaymentStatus, subscription_ref::SubscriptionRef,
};

/// An invoice, its amounts in minor units of its currency. Lists carry what the invoice itself
/// holds; `lines`, `payments` and `credit_notes` are read on a single one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Invoice {
    /// `total + carried_balance - applied_credits - amount_paid`.
    pub amount_due: i64,

    /// What payments (and credit notes cancelling its debt) settled of it.
    pub amount_paid: i64,

    /// Paid credit drawn on it, after tax.
    pub applied_credits: i64,

    /// Whether it is charged automatically to its subscription's payment method, first and on
    /// each retry; `false`: never, until set back (`dunning_status: paused` while it is due).
    pub auto_collection: bool,

    /// Debts carried in from earlier invoices, less a debt it carried to a later one.
    pub carried_balance: i64,

    /// The consolidated invoice this draft was merged into, which bills it in its place.
    pub consolidated_into: Option<InvoiceRef>,

    /// The invoice reissued in place of this one.
    pub corrected_by: Option<InvoiceRef>,

    /// The invoice this one corrects (cancelled by a credit note and reissued as this one).
    pub corrects: Option<InvoiceRef>,

    /// The coupons it applied.
    pub coupons: Vec<DocumentCoupon>,

    /// When it was created, as a draft or issued at once.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The credit notes issued against it: `GET /api/v2/credit-notes/{id}`.
    pub credit_notes: Option<Vec<CreditNoteRef>>,

    /// ISO 4217: every amount of the invoice is in its minor units.
    pub currency: String,

    /// Values of the tenant's invoice properties, by key.
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,

    /// The customer billed.
    pub customer: CustomerRef,

    /// The customer as the invoice prints it.
    pub customer_details: DocumentCustomer,

    /// What coupons and discounts took off, before tax.
    pub discount: i64,

    /// When it is due: `invoice_date` plus `net_terms`, unless set by hand; absent on a draft
    /// whose due date is computed when it is issued.
    pub due_date: Option<chrono::NaiveDate>,

    /// Where the automatic charge's retries stand; read on a single invoice, absent from lists
    /// and outside dunning (no automatic charge failed and none is paused, or nothing is due).
    pub dunning_status: Option<DunningStatus>,

    /// Whether the structured e-invoice was produced; none when e-invoicing was off.
    pub einvoicing_status: Option<EInvoicingStatus>,

    /// Which of its files (PDF, e-invoice XML) are ready to download.
    pub files: DocumentFiles,

    /// When it was issued.
    pub finalized_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The invoice's id, `inv_…`.
    pub id: InvoiceId,

    /// When it is issued; a draft's, the date finalizing it today would stamp.
    pub invoice_date: chrono::NaiveDate,

    /// Its lines, as issued; read on a single invoice, absent from lists.
    pub lines: Option<Vec<DocumentLine>>,

    /// When it was written off.
    pub marked_uncollectible_at: Option<chrono::DateTime<chrono::Utc>>,

    /// A note printed on the invoice.
    pub memo: Option<String>,

    /// Days it is due after it is issued.
    pub net_terms: i32,

    /// When the automatic charge is retried next, as the dunning policy plans it; absent once
    /// none is planned.
    pub next_payment_attempt_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Its number as printed, from the invoicing entity's sequence when it is finalized; absent
    /// until then, and on an invoice closed or voided without being finalized.
    pub number: Option<String>,

    /// When it was paid in full.
    pub paid_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The automatic charges that failed so far (the customer's own attempts are not counted);
    /// read on a single invoice, absent from lists.
    pub payment_attempt_count: Option<i32>,

    /// What is paid of it.
    pub payment_status: PaymentStatus,

    /// Its payments and refunds, by when they were processed (those not processed yet first).
    pub payments: Option<Vec<InvoicePayment>>,

    /// The day after the last its lines bill, exclusive (`[period_start, period_end)`); absent on
    /// an invoice of no period. Dates are UTC days.
    pub period_end: Option<chrono::NaiveDate>,

    /// The first day its lines bill (a renewal billing usage in arrears starts on the period it
    /// closes), or its own date for an invoice of no period.
    pub period_start: chrono::NaiveDate,

    /// Promotional credit taken off before tax.
    pub promotional_credits: i64,

    /// The customer's purchase order number, printed on the invoice.
    pub purchase_order: Option<String>,

    /// The payment reference a transfer quotes: the number's letters and digits, set when it is
    /// finalized.
    pub reference: Option<String>,

    /// Where it is in its life.
    pub status: InvoiceStatus,

    /// The subscription it bills; absent on a one-off invoice.
    pub subscription: Option<SubscriptionRef>,

    /// Before discounts, credit and tax.
    pub subtotal: i64,

    /// The tax, the sum of `taxes`.
    pub tax: i64,

    /// Its prices were quoted tax included. Amounts are net all the same: the tax was carved out.
    pub tax_inclusive: bool,

    /// Its tax, one entry per rate.
    pub taxes: Vec<DocumentTax>,

    /// `subtotal - discount - promotional_credits + tax`.
    pub total: i64,

    /// Why it was issued.
    pub r#type: InvoiceType,

    /// When it last changed: any edit of a draft (its lines, its customer's details, its annexes),
    /// its issue, its payment, its custom properties. What `updated_after` filters on.
    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// When it was voided.
    pub voided_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Invoice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_due: i64,
        amount_paid: i64,
        applied_credits: i64,
        auto_collection: bool,
        carried_balance: i64,
        coupons: Vec<DocumentCoupon>,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        custom_properties: std::collections::HashMap<String, serde_json::Value>,
        customer: CustomerRef,
        customer_details: DocumentCustomer,
        discount: i64,
        files: DocumentFiles,
        id: impl Into<InvoiceId>,
        invoice_date: chrono::NaiveDate,
        net_terms: i32,
        payment_status: impl Into<PaymentStatus>,
        period_start: chrono::NaiveDate,
        promotional_credits: i64,
        status: impl Into<InvoiceStatus>,
        subtotal: i64,
        tax: i64,
        tax_inclusive: bool,
        taxes: Vec<DocumentTax>,
        total: i64,
        r#type: impl Into<InvoiceType>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            amount_due,
            amount_paid,
            applied_credits,
            auto_collection,
            carried_balance,
            consolidated_into: None,
            corrected_by: None,
            corrects: None,
            coupons,
            created_at,
            credit_notes: None,
            currency: currency.into(),
            custom_properties,
            customer,
            customer_details,
            discount,
            due_date: None,
            dunning_status: None,
            einvoicing_status: None,
            files,
            finalized_at: None,
            id: id.into(),
            invoice_date,
            lines: None,
            marked_uncollectible_at: None,
            memo: None,
            net_terms,
            next_payment_attempt_at: None,
            number: None,
            paid_at: None,
            payment_attempt_count: None,
            payment_status: payment_status.into(),
            payments: None,
            period_end: None,
            period_start,
            promotional_credits,
            purchase_order: None,
            reference: None,
            status: status.into(),
            subscription: None,
            subtotal,
            tax,
            tax_inclusive,
            taxes,
            total,
            r#type: r#type.into(),
            updated_at,
            voided_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Invoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_due")?;
        let field_1 = fields.required("amount_paid")?;
        let field_2 = fields.required("applied_credits")?;
        let field_3 = fields.required("auto_collection")?;
        let field_4 = fields.required("carried_balance")?;
        let field_5 = fields.optional("consolidated_into")?;
        let field_6 = fields.optional("corrected_by")?;
        let field_7 = fields.optional("corrects")?;
        let field_8 = fields.required("coupons")?;
        let field_9 = fields.required("created_at")?;
        let field_10 = fields.optional("credit_notes")?;
        let field_11 = fields.required("currency")?;
        let field_12 = fields.required("custom_properties")?;
        let field_13 = fields.required("customer")?;
        let field_14 = fields.required("customer_details")?;
        let field_15 = fields.required("discount")?;
        let field_16 = fields.optional("due_date")?;
        let field_17 = fields.optional("dunning_status")?;
        let field_18 = fields.optional("einvoicing_status")?;
        let field_19 = fields.required("files")?;
        let field_20 = fields.optional("finalized_at")?;
        let field_21 = fields.required("id")?;
        let field_22 = fields.required("invoice_date")?;
        let field_23 = fields.optional("lines")?;
        let field_24 = fields.optional("marked_uncollectible_at")?;
        let field_25 = fields.optional("memo")?;
        let field_26 = fields.required("net_terms")?;
        let field_27 = fields.optional("next_payment_attempt_at")?;
        let field_28 = fields.optional("number")?;
        let field_29 = fields.optional("paid_at")?;
        let field_30 = fields.optional("payment_attempt_count")?;
        let field_31 = fields.required("payment_status")?;
        let field_32 = fields.optional("payments")?;
        let field_33 = fields.optional("period_end")?;
        let field_34 = fields.required("period_start")?;
        let field_35 = fields.required("promotional_credits")?;
        let field_36 = fields.optional("purchase_order")?;
        let field_37 = fields.optional("reference")?;
        let field_38 = fields.required("status")?;
        let field_39 = fields.optional("subscription")?;
        let field_40 = fields.required("subtotal")?;
        let field_41 = fields.required("tax")?;
        let field_42 = fields.required("tax_inclusive")?;
        let field_43 = fields.required("taxes")?;
        let field_44 = fields.required("total")?;
        let field_45 = fields.required("type")?;
        let field_46 = fields.required("updated_at")?;
        let field_47 = fields.optional("voided_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_due: field_0,
            amount_paid: field_1,
            applied_credits: field_2,
            auto_collection: field_3,
            carried_balance: field_4,
            consolidated_into: field_5,
            corrected_by: field_6,
            corrects: field_7,
            coupons: field_8,
            created_at: field_9,
            credit_notes: field_10,
            currency: field_11,
            custom_properties: field_12,
            customer: field_13,
            customer_details: field_14,
            discount: field_15,
            due_date: field_16,
            dunning_status: field_17,
            einvoicing_status: field_18,
            files: field_19,
            finalized_at: field_20,
            id: field_21,
            invoice_date: field_22,
            lines: field_23,
            marked_uncollectible_at: field_24,
            memo: field_25,
            net_terms: field_26,
            next_payment_attempt_at: field_27,
            number: field_28,
            paid_at: field_29,
            payment_attempt_count: field_30,
            payment_status: field_31,
            payments: field_32,
            period_end: field_33,
            period_start: field_34,
            promotional_credits: field_35,
            purchase_order: field_36,
            reference: field_37,
            status: field_38,
            subscription: field_39,
            subtotal: field_40,
            tax: field_41,
            tax_inclusive: field_42,
            taxes: field_43,
            total: field_44,
            r#type: field_45,
            updated_at: field_46,
            voided_at: field_47,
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
        out.put("amount_paid", &self.amount_paid)?;
        out.put("applied_credits", &self.applied_credits)?;
        out.put("auto_collection", &self.auto_collection)?;
        out.put("carried_balance", &self.carried_balance)?;
        crate::models::codec::put_some(out, "consolidated_into", &self.consolidated_into)?;
        crate::models::codec::put_some(out, "corrected_by", &self.corrected_by)?;
        crate::models::codec::put_some(out, "corrects", &self.corrects)?;
        out.put("coupons", &self.coupons)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "credit_notes", &self.credit_notes)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        out.put("customer_details", &self.customer_details)?;
        out.put("discount", &self.discount)?;
        crate::models::codec::put_some(out, "due_date", &self.due_date)?;
        crate::models::codec::put_some(out, "dunning_status", &self.dunning_status)?;
        crate::models::codec::put_some(out, "einvoicing_status", &self.einvoicing_status)?;
        out.put("files", &self.files)?;
        crate::models::codec::put_some(out, "finalized_at", &self.finalized_at)?;
        out.put("id", &self.id)?;
        out.put("invoice_date", &self.invoice_date)?;
        crate::models::codec::put_some(out, "lines", &self.lines)?;
        crate::models::codec::put_some(
            out,
            "marked_uncollectible_at",
            &self.marked_uncollectible_at,
        )?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(
            out,
            "next_payment_attempt_at",
            &self.next_payment_attempt_at,
        )?;
        crate::models::codec::put_some(out, "number", &self.number)?;
        crate::models::codec::put_some(out, "paid_at", &self.paid_at)?;
        crate::models::codec::put_some(out, "payment_attempt_count", &self.payment_attempt_count)?;
        out.put("payment_status", &self.payment_status)?;
        crate::models::codec::put_some(out, "payments", &self.payments)?;
        crate::models::codec::put_some(out, "period_end", &self.period_end)?;
        out.put("period_start", &self.period_start)?;
        out.put("promotional_credits", &self.promotional_credits)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        out.put("subtotal", &self.subtotal)?;
        out.put("tax", &self.tax)?;
        out.put("tax_inclusive", &self.tax_inclusive)?;
        out.put("taxes", &self.taxes)?;
        out.put("total", &self.total)?;
        out.put("type", &self.r#type)?;
        out.put("updated_at", &self.updated_at)?;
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
