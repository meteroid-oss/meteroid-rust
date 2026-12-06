// this file is @generated
use super::{customer_ref::CustomerRef, customer_signal_summary::CustomerSignalSummary};

/// A customer's built-in signal raised, escalated or resolved.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerSignalEventData {
    pub customer: CustomerRef,

    pub signal: CustomerSignalSummary,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerSignalEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: CustomerRef, signal: CustomerSignalSummary) -> Self {
        Self {
            customer,
            signal,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerSignalEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("signal")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            signal: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerSignalEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("signal", &self.signal)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerSignalEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerSignalEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
