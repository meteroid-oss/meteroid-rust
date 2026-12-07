// this file is @generated
use super::{address::Address, customer_id::CustomerId};

/// The customer a document is addressed to, as printed: as issued, or the live customer on a
/// draft. The customer itself is the document's `customer`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DocumentCustomer {
    /// As the customer's own reads.
    pub billing_address: Option<Address>,

    /// The billing email.
    pub email: Option<String>,

    /// The integrator's own id of the customer, which requests may name it by.
    pub external_id: Option<String>,

    /// The customer's id.
    pub id: CustomerId,

    /// A company's name, or a person's full name.
    pub name: String,

    /// The VAT number printed.
    pub vat_number: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DocumentCustomer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<CustomerId>, name: impl Into<String>) -> Self {
        Self {
            billing_address: None,
            email: None,
            external_id: None,
            id: id.into(),
            name: name.into(),
            vat_number: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DocumentCustomer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("billing_address")?;
        let field_1 = fields.optional("email")?;
        let field_2 = fields.optional("external_id")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.optional("vat_number")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_address: field_0,
            email: field_1,
            external_id: field_2,
            id: field_3,
            name: field_4,
            vat_number: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DocumentCustomer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "billing_address", &self.billing_address)?;
        crate::models::codec::put_some(out, "email", &self.email)?;
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "vat_number", &self.vat_number)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DocumentCustomer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DocumentCustomer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
