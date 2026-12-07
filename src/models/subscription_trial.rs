// this file is @generated
use super::{
    first_charge_estimate::FirstChargeEstimate, offer_ref::OfferRef, plan_ref::PlanRef,
    trial_at_end::TrialAtEnd, trial_missing_payment_method::TrialMissingPaymentMethod,
    trial_status::TrialStatus,
};

/// The subscription's trial, the free period before it is billed, as recorded at its start;
/// absent when it has none. Lists carry its `status`, `days` and dates; the rest is read on a
/// single subscription.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionTrial {
    /// What its end does.
    pub at_end: Option<TrialAtEnd>,

    /// The day billing starts when the subscription converts: its end.
    pub billing_start_date: chrono::NaiveDate,

    /// Its length in days, from its start.
    pub days: i32,

    /// Exclusive: the day after its last.
    pub end_date: chrono::NaiveDate,

    /// When it ended; absent while it runs.
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The plan whose entitlements it gives over the subscription's own; none: its own.
    pub entitlements_from: Option<PlanRef>,

    /// What its end is estimated to charge first, while it runs and converts.
    pub first_charge_estimate: Option<FirstChargeEstimate>,

    /// Whether the subscription has a payment method it is charged or invoiced with.
    pub has_payment_method: Option<bool>,

    /// What a converting end does if the subscription is charged automatically and has no
    /// payment method then.
    pub missing_payment_method: Option<TrialMissingPaymentMethod>,

    /// The offer it came from.
    pub offer: Option<OfferRef>,

    /// Its first day.
    pub start_date: chrono::NaiveDate,

    /// Where it stands.
    pub status: TrialStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionTrial {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        billing_start_date: chrono::NaiveDate,
        days: i32,
        end_date: chrono::NaiveDate,
        start_date: chrono::NaiveDate,
        status: impl Into<TrialStatus>,
    ) -> Self {
        Self {
            at_end: None,
            billing_start_date,
            days,
            end_date,
            ended_at: None,
            entitlements_from: None,
            first_charge_estimate: None,
            has_payment_method: None,
            missing_payment_method: None,
            offer: None,
            start_date,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionTrial {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("at_end")?;
        let field_1 = fields.required("billing_start_date")?;
        let field_2 = fields.required("days")?;
        let field_3 = fields.required("end_date")?;
        let field_4 = fields.optional("ended_at")?;
        let field_5 = fields.optional("entitlements_from")?;
        let field_6 = fields.optional("first_charge_estimate")?;
        let field_7 = fields.optional("has_payment_method")?;
        let field_8 = fields.optional("missing_payment_method")?;
        let field_9 = fields.optional("offer")?;
        let field_10 = fields.required("start_date")?;
        let field_11 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            at_end: field_0,
            billing_start_date: field_1,
            days: field_2,
            end_date: field_3,
            ended_at: field_4,
            entitlements_from: field_5,
            first_charge_estimate: field_6,
            has_payment_method: field_7,
            missing_payment_method: field_8,
            offer: field_9,
            start_date: field_10,
            status: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionTrial {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "at_end", &self.at_end)?;
        out.put("billing_start_date", &self.billing_start_date)?;
        out.put("days", &self.days)?;
        out.put("end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "ended_at", &self.ended_at)?;
        crate::models::codec::put_some(out, "entitlements_from", &self.entitlements_from)?;
        crate::models::codec::put_some(out, "first_charge_estimate", &self.first_charge_estimate)?;
        crate::models::codec::put_some(out, "has_payment_method", &self.has_payment_method)?;
        crate::models::codec::put_some(
            out,
            "missing_payment_method",
            &self.missing_payment_method,
        )?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        out.put("start_date", &self.start_date)?;
        out.put("status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionTrial {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionTrial {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
