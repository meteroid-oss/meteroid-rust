// this file is @generated
use super::pending_quantity::PendingQuantity;

/// A managed quantity the subscription holds (seats).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuantityState {
    /// The count in force now, as a decimal string.
    pub held: rust_decimal::Decimal,

    /// The counts to come, soonest first, each the count once it applies.
    pub pending: Vec<PendingQuantity>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuantityState {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(held: rust_decimal::Decimal, pending: Vec<PendingQuantity>) -> Self {
        Self {
            held,
            pending,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuantityState {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("held")?;
        let field_1 = fields.required("pending")?;
        let rest = fields.rest()?;
        Ok(Self {
            held: field_0,
            pending: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuantityState {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("held", &self.held)?;
        out.put("pending", &self.pending)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuantityState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuantityState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
