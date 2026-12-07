// this file is @generated
use super::{
    change_checkout::ChangeCheckout, change_status::ChangeStatus, credit_note_ref::CreditNoteRef,
    invoice_ref::InvoiceRef, scheduled_event_id::ScheduledEventId, subscription::Subscription,
};

/// A change made.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ChangeResult {
    /// The invoice whose payment applies a `pending_payment` change.
    pub awaiting_payment: Option<InvoiceRef>,

    /// The checkout selling a `checkout_required` change.
    pub checkout: Option<ChangeCheckout>,

    /// Credit notes the change issued.
    pub credit_notes: Vec<CreditNoteRef>,

    /// The day it took or takes effect.
    pub effective_date: chrono::NaiveDate,

    /// Invoices the change issued.
    pub invoices: Vec<InvoiceRef>,

    /// The scheduled change, revocable until its date.
    pub scheduled_change: Option<ScheduledEventId>,

    /// Where the change stands.
    pub status: ChangeStatus,

    /// The subscription once changed; left out when it cannot be read back in v2 (data API v2
    /// does not express, read with API v1): the change is made all the same.
    pub subscription: Option<Subscription>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChangeResult {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_notes: Vec<CreditNoteRef>,
        effective_date: chrono::NaiveDate,
        invoices: Vec<InvoiceRef>,
        status: impl Into<ChangeStatus>,
    ) -> Self {
        Self {
            awaiting_payment: None,
            checkout: None,
            credit_notes,
            effective_date,
            invoices,
            scheduled_change: None,
            status: status.into(),
            subscription: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ChangeResult {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("awaiting_payment")?;
        let field_1 = fields.optional("checkout")?;
        let field_2 = fields.required("credit_notes")?;
        let field_3 = fields.required("effective_date")?;
        let field_4 = fields.required("invoices")?;
        let field_5 = fields.optional("scheduled_change")?;
        let field_6 = fields.required("status")?;
        let field_7 = fields.optional("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            awaiting_payment: field_0,
            checkout: field_1,
            credit_notes: field_2,
            effective_date: field_3,
            invoices: field_4,
            scheduled_change: field_5,
            status: field_6,
            subscription: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChangeResult {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "awaiting_payment", &self.awaiting_payment)?;
        crate::models::codec::put_some(out, "checkout", &self.checkout)?;
        out.put("credit_notes", &self.credit_notes)?;
        out.put("effective_date", &self.effective_date)?;
        out.put("invoices", &self.invoices)?;
        crate::models::codec::put_some(out, "scheduled_change", &self.scheduled_change)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChangeResult {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChangeResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
