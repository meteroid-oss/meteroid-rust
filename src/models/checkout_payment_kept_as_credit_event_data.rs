// this file is @generated
use super::{
    checkout_session_id::CheckoutSessionId, customer_id::CustomerId,
    payment_transaction_id::PaymentTransactionId, plan_version_id::PlanVersionId,
    resource_id::ResourceId,
};

/// A self-serve checkout was paid but its subscription could not be created (its resource was
/// sold meanwhile, or is no longer the customer's): the payment is kept as the customer's credit
/// and the checkout is cancelled.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckoutPaymentKeptAsCreditEventData {
    /// Credited to the customer, in the currency's minor units.
    pub amount: i64,

    pub checkout_session_id: CheckoutSessionId,

    pub currency: String,

    pub customer_id: CustomerId,

    /// The payment kept as credit.
    pub payment_id: PaymentTransactionId,

    /// The plan version the checkout sold.
    pub plan_version_id: Option<PlanVersionId>,

    /// Why the subscription was refused.
    pub reason: String,

    /// The resource the subscription was for; absent for the whole customer.
    pub resource_id: Option<ResourceId>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckoutPaymentKeptAsCreditEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        checkout_session_id: impl Into<CheckoutSessionId>,
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        payment_id: impl Into<PaymentTransactionId>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            checkout_session_id: checkout_session_id.into(),
            currency: currency.into(),
            customer_id: customer_id.into(),
            payment_id: payment_id.into(),
            plan_version_id: None,
            reason: reason.into(),
            resource_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CheckoutPaymentKeptAsCreditEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("checkout_session_id")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("customer_id")?;
        let field_4 = fields.required("payment_id")?;
        let field_5 = fields.optional("plan_version_id")?;
        let field_6 = fields.required("reason")?;
        let field_7 = fields.optional("resource_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            checkout_session_id: field_1,
            currency: field_2,
            customer_id: field_3,
            payment_id: field_4,
            plan_version_id: field_5,
            reason: field_6,
            resource_id: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CheckoutPaymentKeptAsCreditEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("checkout_session_id", &self.checkout_session_id)?;
        out.put("currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("payment_id", &self.payment_id)?;
        crate::models::codec::put_some(out, "plan_version_id", &self.plan_version_id)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CheckoutPaymentKeptAsCreditEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CheckoutPaymentKeptAsCreditEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
