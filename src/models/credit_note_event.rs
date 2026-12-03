// this file is @generated
use super::{
    credit_note_id::CreditNoteId, credit_note_status::CreditNoteStatus, customer_id::CustomerId,
    event_id::EventId, event_type::EventType, invoice_id::InvoiceId,
    invoice_line_item::InvoiceLineItem, tax_breakdown_item::TaxBreakdownItem,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditNoteEvent {
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub credit_note_id: CreditNoteId,

    /// Absent while the credit note is a draft — the number is assigned at finalization.
    pub credit_note_number: Option<String>,

    pub credited_amount_cents: i64,

    pub currency: String,

    /// User-defined custom property values, keyed by definition key.
    pub custom_properties: serde_json::Value,

    pub customer_id: CustomerId,

    pub invoice_id: InvoiceId,

    /// Number of the invoice being credited.
    pub invoice_number: Option<String>,

    /// Credited line items (negated amounts).
    pub line_items: Vec<InvoiceLineItem>,

    pub memo: Option<String>,

    pub reason: Option<String>,

    pub refunded_amount_cents: i64,

    pub status: CreditNoteStatus,

    pub subtotal: i64,

    pub tax_amount: i64,

    /// Per-rate tax (VAT) breakdown for the credited amount.
    pub tax_breakdown: Vec<TaxBreakdownItem>,

    pub total: i64,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditNoteEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        credit_note_id: impl Into<CreditNoteId>,
        credited_amount_cents: i64,
        currency: impl Into<String>,
        custom_properties: serde_json::Value,
        customer_id: impl Into<CustomerId>,
        invoice_id: impl Into<InvoiceId>,
        line_items: Vec<InvoiceLineItem>,
        refunded_amount_cents: i64,
        status: impl Into<CreditNoteStatus>,
        subtotal: i64,
        tax_amount: i64,
        tax_breakdown: Vec<TaxBreakdownItem>,
        total: i64,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            created_at,
            credit_note_id: credit_note_id.into(),
            credit_note_number: None,
            credited_amount_cents,
            currency: currency.into(),
            custom_properties,
            customer_id: customer_id.into(),
            invoice_id: invoice_id.into(),
            invoice_number: None,
            line_items,
            memo: None,
            reason: None,
            refunded_amount_cents,
            status: status.into(),
            subtotal,
            tax_amount,
            tax_breakdown,
            total,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditNoteEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("credit_note_id")?;
        let field_2 = fields.optional("credit_note_number")?;
        let field_3 = fields.required("credited_amount_cents")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.required("custom_properties")?;
        let field_6 = fields.required("customer_id")?;
        let field_7 = fields.required("invoice_id")?;
        let field_8 = fields.optional("invoice_number")?;
        let field_9 = fields.required("line_items")?;
        let field_10 = fields.optional("memo")?;
        let field_11 = fields.optional("reason")?;
        let field_12 = fields.required("refunded_amount_cents")?;
        let field_13 = fields.required("status")?;
        let field_14 = fields.required("subtotal")?;
        let field_15 = fields.required("tax_amount")?;
        let field_16 = fields.required("tax_breakdown")?;
        let field_17 = fields.required("total")?;
        let field_18 = fields.required("id")?;
        let field_19 = fields.required("timestamp")?;
        let field_20 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            credit_note_id: field_1,
            credit_note_number: field_2,
            credited_amount_cents: field_3,
            currency: field_4,
            custom_properties: field_5,
            customer_id: field_6,
            invoice_id: field_7,
            invoice_number: field_8,
            line_items: field_9,
            memo: field_10,
            reason: field_11,
            refunded_amount_cents: field_12,
            status: field_13,
            subtotal: field_14,
            tax_amount: field_15,
            tax_breakdown: field_16,
            total: field_17,
            id: field_18,
            timestamp: field_19,
            r#type: field_20,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditNoteEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("credit_note_id", &self.credit_note_id)?;
        crate::models::codec::put_some(out, "credit_note_number", &self.credit_note_number)?;
        out.put("credited_amount_cents", &self.credited_amount_cents)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("invoice_id", &self.invoice_id)?;
        crate::models::codec::put_some(out, "invoice_number", &self.invoice_number)?;
        out.put("line_items", &self.line_items)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("refunded_amount_cents", &self.refunded_amount_cents)?;
        out.put("status", &self.status)?;
        out.put("subtotal", &self.subtotal)?;
        out.put("tax_amount", &self.tax_amount)?;
        out.put("tax_breakdown", &self.tax_breakdown)?;
        out.put("total", &self.total)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditNoteEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditNoteEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
