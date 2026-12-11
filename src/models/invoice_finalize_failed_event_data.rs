// this file is @generated
use super::{
    customer_ref::CustomerRef, invoice_finalize_failure_reason::InvoiceFinalizeFailureReason,
    invoice_ref::InvoiceRef, subscription_ref::SubscriptionRef,
};

/// A draft could not be issued automatically (`invoice.finalize_failed`), sent once as it starts
/// failing: it is retried, and issued once what failed it is fixed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceFinalizeFailedEventData {
    pub customer: CustomerRef,

    /// What to fix, fit to show a user.
    pub error: String,

    pub failed_at: chrono::DateTime<chrono::Utc>,

    pub invoice: InvoiceRef,

    pub reason: InvoiceFinalizeFailureReason,

    pub subscription: Option<SubscriptionRef>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceFinalizeFailedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        error: impl Into<String>,
        failed_at: chrono::DateTime<chrono::Utc>,
        invoice: InvoiceRef,
        reason: impl Into<InvoiceFinalizeFailureReason>,
    ) -> Self {
        Self {
            customer,
            error: error.into(),
            failed_at,
            invoice,
            reason: reason.into(),
            subscription: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceFinalizeFailedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("error")?;
        let field_2 = fields.required("failed_at")?;
        let field_3 = fields.required("invoice")?;
        let field_4 = fields.required("reason")?;
        let field_5 = fields.optional("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            error: field_1,
            failed_at: field_2,
            invoice: field_3,
            reason: field_4,
            subscription: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceFinalizeFailedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("error", &self.error)?;
        out.put("failed_at", &self.failed_at)?;
        out.put("invoice", &self.invoice)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceFinalizeFailedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceFinalizeFailedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
