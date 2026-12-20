// this file is @generated
use super::payment_method_setup_type::PaymentMethodSetupType;

/// A payment method the customer may set up, per their invoicing entity's providers.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PaymentMethodOption {
    /// Whether a set-up starts; when not, `unavailable_reason` says why, as the customer may
    /// read it (a provider refusing the customer's details).
    pub available: bool,

    pub r#type: PaymentMethodSetupType,

    pub unavailable_reason: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentMethodOption {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(available: bool, r#type: impl Into<PaymentMethodSetupType>) -> Self {
        Self {
            available,
            r#type: r#type.into(),
            unavailable_reason: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentMethodOption {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("available")?;
        let field_1 = fields.required("type")?;
        let field_2 = fields.optional("unavailable_reason")?;
        let rest = fields.rest()?;
        Ok(Self {
            available: field_0,
            r#type: field_1,
            unavailable_reason: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentMethodOption {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("available", &self.available)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "unavailable_reason", &self.unavailable_reason)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentMethodOption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentMethodOption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
