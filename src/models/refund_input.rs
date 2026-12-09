// this file is @generated
use super::refund_method::RefundMethod;

/// The refund a `type: refund` note makes as it is issued.
#[derive(Clone, Debug, PartialEq)]
pub struct RefundInput {
    pub method: RefundMethod,

    /// The invoice's payment refunded (`pay_…`, from the invoice's `payments`); by default its
    /// only settled payment the method can refund. Required when it has several.
    pub payment: Option<Option<String>>,

    /// For `external`: the transfer's reference.
    pub reference: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RefundInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(method: impl Into<RefundMethod>) -> Self {
        Self {
            method: method.into(),
            payment: None,
            reference: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `payment`.
    #[must_use]
    pub fn payment(mut self, payment: impl Into<String>) -> Self {
        self.payment = Some(Some(payment.into()));
        self
    }

    /// Sends `payment` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment(mut self) -> Self {
        self.payment = Some(None);
        self
    }

    /// Sets `reference`.
    #[must_use]
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(Some(reference.into()));
        self
    }

    /// Sends `reference` as `null`, clearing it.
    #[must_use]
    pub fn clear_reference(mut self) -> Self {
        self.reference = Some(None);
        self
    }
}

impl crate::models::codec::Decode for RefundInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("method")?;
        let field_1 = fields.nullable("payment")?;
        let field_2 = fields.nullable("reference")?;
        let rest = fields.rest()?;
        Ok(Self {
            method: field_0,
            payment: field_1,
            reference: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RefundInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("method", &self.method)?;
        crate::models::codec::put_some(out, "payment", &self.payment)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RefundInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RefundInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
