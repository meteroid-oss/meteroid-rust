// this file is @generated
use super::money::Money;

/// The next invoice, before and after the offer, tax excluded.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct NextInvoiceChange {
    pub after: Money,

    pub before: Money,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl NextInvoiceChange {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(after: Money, before: Money) -> Self {
        Self {
            after,
            before,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for NextInvoiceChange {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("after")?;
        let field_1 = fields.required("before")?;
        let rest = fields.rest()?;
        Ok(Self {
            after: field_0,
            before: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for NextInvoiceChange {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("after", &self.after)?;
        out.put("before", &self.before)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for NextInvoiceChange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for NextInvoiceChange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
