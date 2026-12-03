// this file is @generated
use super::{
    customer_id::CustomerId, e_invoicing_finding::EInvoicingFinding,
    e_invoicing_status::EInvoicingStatus, event_id::EventId, event_type::EventType,
    invoice_id::InvoiceId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceDocumentsEvent {
    pub customer_id: CustomerId,

    /// Set when generation failed for a reason that is not a business rule.
    pub einvoicing_error: Option<String>,

    /// Empty unless the status is `failed`.
    pub einvoicing_findings: Vec<EInvoicingFinding>,

    /// The profile the document was checked against, e.g. "EN 16931".
    pub einvoicing_profile: Option<String>,

    /// Absent when the invoicing entity had not opted in.
    pub einvoicing_status: Option<EInvoicingStatus>,

    pub invoice_id: InvoiceId,

    pub pdf_document_id: String,

    /// The structured e-invoice stored beside the PDF, when one was produced.
    pub xml_document_id: Option<String>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceDocumentsEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer_id: impl Into<CustomerId>,
        einvoicing_findings: Vec<EInvoicingFinding>,
        invoice_id: impl Into<InvoiceId>,
        pdf_document_id: impl Into<String>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            customer_id: customer_id.into(),
            einvoicing_error: None,
            einvoicing_findings,
            einvoicing_profile: None,
            einvoicing_status: None,
            invoice_id: invoice_id.into(),
            pdf_document_id: pdf_document_id.into(),
            xml_document_id: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceDocumentsEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer_id")?;
        let field_1 = fields.optional("einvoicing_error")?;
        let field_2 = fields.required("einvoicing_findings")?;
        let field_3 = fields.optional("einvoicing_profile")?;
        let field_4 = fields.optional("einvoicing_status")?;
        let field_5 = fields.required("invoice_id")?;
        let field_6 = fields.required("pdf_document_id")?;
        let field_7 = fields.optional("xml_document_id")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("timestamp")?;
        let field_10 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer_id: field_0,
            einvoicing_error: field_1,
            einvoicing_findings: field_2,
            einvoicing_profile: field_3,
            einvoicing_status: field_4,
            invoice_id: field_5,
            pdf_document_id: field_6,
            xml_document_id: field_7,
            id: field_8,
            timestamp: field_9,
            r#type: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceDocumentsEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "einvoicing_error", &self.einvoicing_error)?;
        out.put("einvoicing_findings", &self.einvoicing_findings)?;
        crate::models::codec::put_some(out, "einvoicing_profile", &self.einvoicing_profile)?;
        crate::models::codec::put_some(out, "einvoicing_status", &self.einvoicing_status)?;
        out.put("invoice_id", &self.invoice_id)?;
        out.put("pdf_document_id", &self.pdf_document_id)?;
        crate::models::codec::put_some(out, "xml_document_id", &self.xml_document_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceDocumentsEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceDocumentsEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
