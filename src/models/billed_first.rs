// this file is @generated
use super::{invoice_ref::InvoiceRef, subscription_ref::SubscriptionRef};

/// A pending invoice billed before this one that draws on the same customer-wide credit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct BilledFirst {
    /// The invoice, once drafted.
    pub invoice: Option<InvoiceRef>,

    pub invoice_date: chrono::NaiveDate,

    /// The subscription it bills.
    pub subscription: Option<SubscriptionRef>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BilledFirst {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(invoice_date: chrono::NaiveDate) -> Self {
        Self {
            invoice: None,
            invoice_date,
            subscription: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for BilledFirst {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("invoice")?;
        let field_1 = fields.required("invoice_date")?;
        let field_2 = fields.optional("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            invoice: field_0,
            invoice_date: field_1,
            subscription: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BilledFirst {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "invoice", &self.invoice)?;
        out.put("invoice_date", &self.invoice_date)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BilledFirst {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BilledFirst {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
