// this file is @generated
use super::{
    checkout_session::CheckoutSession, customer_ref::CustomerRef,
    payment_transaction_id::PaymentTransactionId, plan_ref::PlanRef, resource_ref::ResourceRef,
};

/// A self-serve checkout was paid but its subscription could not be created (its resource was
/// sold meanwhile, or is no longer the customer's): the payment is kept as the customer's credit
/// and the session is cancelled.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckoutPaymentKeptAsCreditEventData {
    /// Credited to the customer, in minor units of `currency`.
    pub amount: i64,

    /// The checkout session, cancelled, as `GET /checkout-sessions/{id}` reads it.
    pub checkout_session: CheckoutSession,

    pub currency: String,

    pub customer: CustomerRef,

    /// The payment kept as credit.
    pub payment: PaymentTransactionId,

    /// The plan the session sold, with its version.
    pub plan: Option<PlanRef>,

    /// Why the subscription was refused.
    pub reason: String,

    /// The resource the subscription was for; absent for the whole customer.
    pub resource: Option<ResourceRef>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckoutPaymentKeptAsCreditEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        checkout_session: CheckoutSession,
        currency: impl Into<String>,
        customer: CustomerRef,
        payment: impl Into<PaymentTransactionId>,
        reason: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            checkout_session,
            currency: currency.into(),
            customer,
            payment: payment.into(),
            plan: None,
            reason: reason.into(),
            resource: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CheckoutPaymentKeptAsCreditEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("checkout_session")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("customer")?;
        let field_4 = fields.required("payment")?;
        let field_5 = fields.optional("plan")?;
        let field_6 = fields.required("reason")?;
        let field_7 = fields.optional("resource")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            checkout_session: field_1,
            currency: field_2,
            customer: field_3,
            payment: field_4,
            plan: field_5,
            reason: field_6,
            resource: field_7,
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
        out.put("checkout_session", &self.checkout_session)?;
        out.put("currency", &self.currency)?;
        out.put("customer", &self.customer)?;
        out.put("payment", &self.payment)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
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
