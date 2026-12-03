// this file is @generated
use super::payment_method_type_enum::PaymentMethodTypeEnum;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PaymentMethodInfo {
    pub account_number_hint: Option<String>,

    pub card_brand: Option<String>,

    pub card_last4: Option<String>,

    pub payment_method_type: PaymentMethodTypeEnum,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentMethodInfo {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(payment_method_type: impl Into<PaymentMethodTypeEnum>) -> Self {
        Self {
            account_number_hint: None,
            card_brand: None,
            card_last4: None,
            payment_method_type: payment_method_type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentMethodInfo {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("account_number_hint")?;
        let field_1 = fields.optional("card_brand")?;
        let field_2 = fields.optional("card_last4")?;
        let field_3 = fields.required("payment_method_type")?;
        let rest = fields.rest()?;
        Ok(Self {
            account_number_hint: field_0,
            card_brand: field_1,
            card_last4: field_2,
            payment_method_type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentMethodInfo {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "account_number_hint", &self.account_number_hint)?;
        crate::models::codec::put_some(out, "card_brand", &self.card_brand)?;
        crate::models::codec::put_some(out, "card_last4", &self.card_last4)?;
        out.put("payment_method_type", &self.payment_method_type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentMethodInfo {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentMethodInfo {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
