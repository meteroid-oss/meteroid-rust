// this file is @generated
use super::{
    customer_payment_method_id::CustomerPaymentMethodId, payment_card::PaymentCard,
    payment_method_type::PaymentMethodType,
};

/// An instrument the customer saved with a payment provider.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PaymentMethod {
    /// The end of a bank account's number, for a debit or a transfer.
    pub account_number_hint: Option<String>,

    /// A card's details; absent on another type.
    pub card: Option<PaymentCard>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The customer's default: what an invoice, a top-up or an automatic top-up is charged with
    /// when it names none. One payment method of a customer at most.
    pub default: bool,

    /// Its id: what a top-up's `payment_method` names.
    pub id: CustomerPaymentMethodId,

    /// As the customer knows it: `Visa •••• 4242`, `SEPA Direct Debit •••• 1234`.
    pub label: String,

    pub r#type: PaymentMethodType,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentMethod {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        default: bool,
        id: impl Into<CustomerPaymentMethodId>,
        label: impl Into<String>,
        r#type: impl Into<PaymentMethodType>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            account_number_hint: None,
            card: None,
            created_at,
            default,
            id: id.into(),
            label: label.into(),
            r#type: r#type.into(),
            updated_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentMethod {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("account_number_hint")?;
        let field_1 = fields.optional("card")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("default")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.required("label")?;
        let field_6 = fields.required("type")?;
        let field_7 = fields.required("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            account_number_hint: field_0,
            card: field_1,
            created_at: field_2,
            default: field_3,
            id: field_4,
            label: field_5,
            r#type: field_6,
            updated_at: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentMethod {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "account_number_hint", &self.account_number_hint)?;
        crate::models::codec::put_some(out, "card", &self.card)?;
        out.put("created_at", &self.created_at)?;
        out.put("default", &self.default)?;
        out.put("id", &self.id)?;
        out.put("label", &self.label)?;
        out.put("type", &self.r#type)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentMethod {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentMethod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
