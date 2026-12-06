// this file is @generated
use super::invoice_id::InvoiceId;

/// An invoice named by another resource.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceRef {
    /// The invoice's id.
    pub id: InvoiceId,

    /// Its invoice number.
    pub number: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<InvoiceId>, number: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            number: number.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("id")?;
        let field_1 = fields.required("number")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            number: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("id", &self.id)?;
        out.put("number", &self.number)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
