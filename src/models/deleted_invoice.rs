// this file is @generated
use super::invoice_id::InvoiceId;

/// The draft invoice `invoice.deleted` is about: it is gone, so only its id is known.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DeletedInvoice {
    pub id: InvoiceId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DeletedInvoice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<InvoiceId>) -> Self {
        Self {
            id: id.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DeletedInvoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("id")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DeletedInvoice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("id", &self.id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DeletedInvoice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DeletedInvoice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
