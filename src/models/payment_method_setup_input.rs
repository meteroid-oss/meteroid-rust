// this file is @generated
use super::payment_method_setup_type::PaymentMethodSetupType;

#[derive(Clone, Debug, PartialEq)]
pub struct PaymentMethodSetupInput {
    /// Your page the customer comes back to, with
    /// `meteroid_status=succeeded|processing|failed|canceled`. A hint for your UI: confirm with
    /// the payment methods' list or a webhook.
    pub return_url: String,

    pub r#type: PaymentMethodSetupType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentMethodSetupInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(return_url: impl Into<String>, r#type: impl Into<PaymentMethodSetupType>) -> Self {
        Self {
            return_url: return_url.into(),
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentMethodSetupInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("return_url")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            return_url: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentMethodSetupInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("return_url", &self.return_url)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentMethodSetupInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentMethodSetupInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
