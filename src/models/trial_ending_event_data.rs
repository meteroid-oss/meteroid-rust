// this file is @generated
use super::{
    customer_ref::CustomerRef, first_charge_estimate::FirstChargeEstimate,
    subscription::Subscription,
};

/// A subscription's trial ends within 7 days, once per trial end (at its start when it is
/// shorter).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TrialEndingEventData {
    /// When billing starts, the trial converting at its end; absent when its end cancels the
    /// subscription, switches plan or waits for a decision.
    pub billing_start_date: Option<chrono::NaiveDate>,

    pub customer: CustomerRef,

    /// The trial's end, exclusive.
    pub end_date: chrono::NaiveDate,

    /// What the trial's end is estimated to charge first, when it converts.
    pub first_charge_estimate: Option<FirstChargeEstimate>,

    /// Whether the subscription has a payment method it is charged or invoiced with.
    pub has_payment_method: bool,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TrialEndingEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        end_date: chrono::NaiveDate,
        has_payment_method: bool,
        subscription: Subscription,
    ) -> Self {
        Self {
            billing_start_date: None,
            customer,
            end_date,
            first_charge_estimate: None,
            has_payment_method,
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TrialEndingEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("billing_start_date")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("end_date")?;
        let field_3 = fields.optional("first_charge_estimate")?;
        let field_4 = fields.required("has_payment_method")?;
        let field_5 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_start_date: field_0,
            customer: field_1,
            end_date: field_2,
            first_charge_estimate: field_3,
            has_payment_method: field_4,
            subscription: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TrialEndingEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "billing_start_date", &self.billing_start_date)?;
        out.put("customer", &self.customer)?;
        out.put("end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "first_charge_estimate", &self.first_charge_estimate)?;
        out.put("has_payment_method", &self.has_payment_method)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TrialEndingEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TrialEndingEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
