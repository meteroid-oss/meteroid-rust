// this file is @generated
use super::{electronic_address::ElectronicAddress, invoicing_entity_id::InvoicingEntityId};

/// How the customer's invoices are issued and sent.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerInvoicing {
    /// The reference the customer routes invoices by (a Leitweg-ID), BT-10 of an e-invoice.
    pub buyer_reference: Option<String>,

    /// Where the customer receives e-invoices, BT-49 of an e-invoice.
    pub electronic_address: Option<ElectronicAddress>,

    /// Where invoices are sent, beside `email`.
    pub emails: Vec<String>,

    /// The invoicing entity issuing them (`GET /api/v2/invoicing-entities/{id}`).
    pub entity: InvoicingEntityId,

    /// Document languages, most preferred first (BCP 47); empty follows the invoicing entity.
    pub preferred_locales: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerInvoicing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        emails: Vec<String>,
        entity: impl Into<InvoicingEntityId>,
        preferred_locales: Vec<String>,
    ) -> Self {
        Self {
            buyer_reference: None,
            electronic_address: None,
            emails,
            entity: entity.into(),
            preferred_locales,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerInvoicing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("buyer_reference")?;
        let field_1 = fields.optional("electronic_address")?;
        let field_2 = fields.required("emails")?;
        let field_3 = fields.required("entity")?;
        let field_4 = fields.required("preferred_locales")?;
        let rest = fields.rest()?;
        Ok(Self {
            buyer_reference: field_0,
            electronic_address: field_1,
            emails: field_2,
            entity: field_3,
            preferred_locales: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerInvoicing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "buyer_reference", &self.buyer_reference)?;
        crate::models::codec::put_some(out, "electronic_address", &self.electronic_address)?;
        out.put("emails", &self.emails)?;
        out.put("entity", &self.entity)?;
        out.put("preferred_locales", &self.preferred_locales)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerInvoicing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerInvoicing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
