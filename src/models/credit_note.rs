// this file is @generated
use super::{
    credit_note_id::CreditNoteId, credit_note_origin::CreditNoteOrigin,
    credit_note_status::CreditNoteStatus, credit_note_type::CreditNoteType,
    customer_ref::CustomerRef, document_customer::DocumentCustomer, document_files::DocumentFiles,
    document_line::DocumentLine, document_tax::DocumentTax, e_invoicing_status::EInvoicingStatus,
    invoice_ref::InvoiceRef, refund_status::RefundStatus, subscription_ref::SubscriptionRef,
};

/// A credit note, its amounts in minor units of its currency and negative, as it gives back.
/// Lists carry what the note itself holds; `lines` are read on a single one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditNote {
    /// When it was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// Of the total, what went to the customer's credit balance (positive).
    pub credited: i64,

    /// ISO 4217, its invoice's.
    pub currency: String,

    /// Values of the tenant's credit note properties, by key.
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,

    /// The customer credited.
    pub customer: CustomerRef,

    /// The customer as the note prints it.
    pub customer_details: DocumentCustomer,

    /// Of the total, the invoice's debt it cancelled (positive).
    pub debt_cancelled: i64,

    /// Whether the structured e-invoice was produced; none when e-invoicing was off.
    pub einvoicing_status: Option<EInvoicingStatus>,

    /// Which of its files (PDF, e-invoice XML) are ready to download.
    pub files: DocumentFiles,

    /// When it was issued.
    pub finalized_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The credit note's id.
    pub id: CreditNoteId,

    /// The invoice it credits: `GET /api/v2/invoices/{id}`.
    pub invoice: InvoiceRef,

    /// Its lines, as issued; read on a single note, absent from lists.
    pub lines: Option<Vec<DocumentLine>>,

    /// A note printed on it.
    pub memo: Option<String>,

    /// Its number as printed.
    pub number: String,

    /// Who issued it, and why.
    pub origin: CreditNoteOrigin,

    /// Why it was issued.
    pub reason: Option<String>,

    /// Where the money of a refund note stands; read on a single note, absent from lists and on
    /// other notes.
    pub refund_status: Option<RefundStatus>,

    /// Of the total, what is to be refunded in money (positive): `refund_status` says whether
    /// the money moved.
    pub refunded: i64,

    /// Where it is.
    pub status: CreditNoteStatus,

    /// The subscription its invoice bills; absent for a one-off invoice's.
    pub subscription: Option<SubscriptionRef>,

    /// Before tax.
    pub subtotal: i64,

    /// The tax given back.
    pub tax: i64,

    /// Its tax, one entry per rate.
    pub taxes: Vec<DocumentTax>,

    /// `subtotal + tax`.
    pub total: i64,

    /// How the credited amount goes back to the customer.
    pub r#type: CreditNoteType,

    /// When it last changed.
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    /// When it was voided.
    pub voided_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditNote {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        credited: i64,
        currency: impl Into<String>,
        custom_properties: std::collections::HashMap<String, serde_json::Value>,
        customer: CustomerRef,
        customer_details: DocumentCustomer,
        debt_cancelled: i64,
        files: DocumentFiles,
        id: impl Into<CreditNoteId>,
        invoice: InvoiceRef,
        number: impl Into<String>,
        origin: impl Into<CreditNoteOrigin>,
        refunded: i64,
        status: impl Into<CreditNoteStatus>,
        subtotal: i64,
        tax: i64,
        taxes: Vec<DocumentTax>,
        total: i64,
        r#type: impl Into<CreditNoteType>,
    ) -> Self {
        Self {
            created_at,
            credited,
            currency: currency.into(),
            custom_properties,
            customer,
            customer_details,
            debt_cancelled,
            einvoicing_status: None,
            files,
            finalized_at: None,
            id: id.into(),
            invoice,
            lines: None,
            memo: None,
            number: number.into(),
            origin: origin.into(),
            reason: None,
            refund_status: None,
            refunded,
            status: status.into(),
            subscription: None,
            subtotal,
            tax,
            taxes,
            total,
            r#type: r#type.into(),
            updated_at: None,
            voided_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditNote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("credited")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("custom_properties")?;
        let field_4 = fields.required("customer")?;
        let field_5 = fields.required("customer_details")?;
        let field_6 = fields.required("debt_cancelled")?;
        let field_7 = fields.optional("einvoicing_status")?;
        let field_8 = fields.required("files")?;
        let field_9 = fields.optional("finalized_at")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.required("invoice")?;
        let field_12 = fields.optional("lines")?;
        let field_13 = fields.optional("memo")?;
        let field_14 = fields.required("number")?;
        let field_15 = fields.required("origin")?;
        let field_16 = fields.optional("reason")?;
        let field_17 = fields.optional("refund_status")?;
        let field_18 = fields.required("refunded")?;
        let field_19 = fields.required("status")?;
        let field_20 = fields.optional("subscription")?;
        let field_21 = fields.required("subtotal")?;
        let field_22 = fields.required("tax")?;
        let field_23 = fields.required("taxes")?;
        let field_24 = fields.required("total")?;
        let field_25 = fields.required("type")?;
        let field_26 = fields.optional("updated_at")?;
        let field_27 = fields.optional("voided_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            credited: field_1,
            currency: field_2,
            custom_properties: field_3,
            customer: field_4,
            customer_details: field_5,
            debt_cancelled: field_6,
            einvoicing_status: field_7,
            files: field_8,
            finalized_at: field_9,
            id: field_10,
            invoice: field_11,
            lines: field_12,
            memo: field_13,
            number: field_14,
            origin: field_15,
            reason: field_16,
            refund_status: field_17,
            refunded: field_18,
            status: field_19,
            subscription: field_20,
            subtotal: field_21,
            tax: field_22,
            taxes: field_23,
            total: field_24,
            r#type: field_25,
            updated_at: field_26,
            voided_at: field_27,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditNote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("credited", &self.credited)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        out.put("customer_details", &self.customer_details)?;
        out.put("debt_cancelled", &self.debt_cancelled)?;
        crate::models::codec::put_some(out, "einvoicing_status", &self.einvoicing_status)?;
        out.put("files", &self.files)?;
        crate::models::codec::put_some(out, "finalized_at", &self.finalized_at)?;
        out.put("id", &self.id)?;
        out.put("invoice", &self.invoice)?;
        crate::models::codec::put_some(out, "lines", &self.lines)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        out.put("number", &self.number)?;
        out.put("origin", &self.origin)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "refund_status", &self.refund_status)?;
        out.put("refunded", &self.refunded)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        out.put("subtotal", &self.subtotal)?;
        out.put("tax", &self.tax)?;
        out.put("taxes", &self.taxes)?;
        out.put("total", &self.total)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "voided_at", &self.voided_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditNote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditNote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
