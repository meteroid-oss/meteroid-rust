// this file is @generated
use super::{invoice_payment::InvoicePayment, invoice_ref::InvoiceRef};

/// A payment's outcome (refunded, reversed, reinstated, failed): the payment as its invoice lists
/// it, and the invoice when it pays one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PaymentEventData {
    /// Absent for a payment of no invoice (a top-up, a checkout).
    pub invoice: Option<InvoiceRef>,

    pub payment: InvoicePayment,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(payment: InvoicePayment) -> Self {
        Self {
            invoice: None,
            payment,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("invoice")?;
        let field_1 = fields.required("payment")?;
        let rest = fields.rest()?;
        Ok(Self {
            invoice: field_0,
            payment: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "invoice", &self.invoice)?;
        out.put("payment", &self.payment)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
