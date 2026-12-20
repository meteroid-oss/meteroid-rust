// this file is @generated
use super::payment_method_setup_type::PaymentMethodSetupType;

/// Where to send the customer's browser to add the payment method.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PaymentMethodSetup {
    pub r#type: PaymentMethodSetupType,

    /// The provider's page (Mollie, GoCardless, Stancer), or the portal's form for a provider
    /// whose form mounts in a page (Stripe). Single use: start a new set-up for a new attempt.
    pub url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentMethodSetup {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(r#type: impl Into<PaymentMethodSetupType>, url: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            url: url.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentMethodSetup {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("type")?;
        let field_1 = fields.required("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            r#type: field_0,
            url: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentMethodSetup {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("type", &self.r#type)?;
        out.put("url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentMethodSetup {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentMethodSetup {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
