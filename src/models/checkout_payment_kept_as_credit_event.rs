// this file is @generated
use super::{
    checkout_session_id::CheckoutSessionId, customer_id::CustomerId, event_id::EventId,
    event_type::EventType, payment_transaction_id::PaymentTransactionId,
    plan_version_id::PlanVersionId, resource_id::ResourceId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckoutPaymentKeptAsCreditEvent {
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

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckoutPaymentKeptAsCreditEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        checkout_session_id: impl Into<CheckoutSessionId>,
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        payment_id: impl Into<PaymentTransactionId>,
        reason: impl Into<String>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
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
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CheckoutPaymentKeptAsCreditEvent {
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
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("timestamp")?;
        let field_10 = fields.required("type")?;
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
            id: field_8,
            timestamp: field_9,
            r#type: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CheckoutPaymentKeptAsCreditEvent {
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
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CheckoutPaymentKeptAsCreditEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CheckoutPaymentKeptAsCreditEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
