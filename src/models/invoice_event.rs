// this file is @generated
use super::{
    customer_id::CustomerId, event_id::EventId, event_type::EventType, invoice_id::InvoiceId,
    invoice_status::InvoiceStatus,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceEvent {
    /// Set on `invoice.consolidated`: the parent invoice this one was merged into.
    pub consolidated_into_invoice_id: Option<InvoiceId>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub currency: String,

    /// User-defined custom property values, keyed by definition key.
    pub custom_properties: serde_json::Value,

    pub customer_id: CustomerId,

    pub invoice_id: InvoiceId,

    /// Absent while the invoice is a draft — the number is assigned at finalization.
    pub invoice_number: Option<String>,

    /// Set on a corrective invoice: the cancelled invoice this one replaces
    /// ("cancels and replaces"). The original is credited in full by a credit note.
    pub parent_invoice_id: Option<InvoiceId>,

    /// On `invoice.paid`: true when finalized credit notes, not a payment, settled the invoice's
    /// whole total. Nothing was collected, so it books no cash. False on every other event.
    pub settled_by_credit_notes: bool,

    pub status: InvoiceStatus,

    pub tax_amount: i64,

    pub total: i64,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        custom_properties: serde_json::Value,
        customer_id: impl Into<CustomerId>,
        invoice_id: impl Into<InvoiceId>,
        settled_by_credit_notes: bool,
        status: impl Into<InvoiceStatus>,
        tax_amount: i64,
        total: i64,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            consolidated_into_invoice_id: None,
            created_at,
            currency: currency.into(),
            custom_properties,
            customer_id: customer_id.into(),
            invoice_id: invoice_id.into(),
            invoice_number: None,
            parent_invoice_id: None,
            settled_by_credit_notes,
            status: status.into(),
            tax_amount,
            total,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("consolidated_into_invoice_id")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("custom_properties")?;
        let field_4 = fields.required("customer_id")?;
        let field_5 = fields.required("invoice_id")?;
        let field_6 = fields.optional("invoice_number")?;
        let field_7 = fields.optional("parent_invoice_id")?;
        let field_8 = fields.required("settled_by_credit_notes")?;
        let field_9 = fields.required("status")?;
        let field_10 = fields.required("tax_amount")?;
        let field_11 = fields.required("total")?;
        let field_12 = fields.required("id")?;
        let field_13 = fields.required("timestamp")?;
        let field_14 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            consolidated_into_invoice_id: field_0,
            created_at: field_1,
            currency: field_2,
            custom_properties: field_3,
            customer_id: field_4,
            invoice_id: field_5,
            invoice_number: field_6,
            parent_invoice_id: field_7,
            settled_by_credit_notes: field_8,
            status: field_9,
            tax_amount: field_10,
            total: field_11,
            id: field_12,
            timestamp: field_13,
            r#type: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(
            out,
            "consolidated_into_invoice_id",
            &self.consolidated_into_invoice_id,
        )?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("invoice_id", &self.invoice_id)?;
        crate::models::codec::put_some(out, "invoice_number", &self.invoice_number)?;
        crate::models::codec::put_some(out, "parent_invoice_id", &self.parent_invoice_id)?;
        out.put("settled_by_credit_notes", &self.settled_by_credit_notes)?;
        out.put("status", &self.status)?;
        out.put("tax_amount", &self.tax_amount)?;
        out.put("total", &self.total)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
