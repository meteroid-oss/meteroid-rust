// this file is @generated
use super::{
    customer_id::CustomerId, subscription_id::SubscriptionId, trial_end_outcome::TrialEndOutcome,
};

/// A subscription's trial ended, and how; sent again when an outcome awaiting a payment or a
/// decision resolves.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TrialEndedEventData {
    pub customer_id: CustomerId,

    pub ended_at: chrono::DateTime<chrono::Utc>,

    pub outcome: TrialEndOutcome,

    pub subscription_id: SubscriptionId,

    /// The trial's end, exclusive.
    pub trial_end: chrono::NaiveDate,

    /// The trial offer it was redeemed from.
    pub trial_offer_id: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TrialEndedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer_id: impl Into<CustomerId>,
        ended_at: chrono::DateTime<chrono::Utc>,
        outcome: impl Into<TrialEndOutcome>,
        subscription_id: impl Into<SubscriptionId>,
        trial_end: chrono::NaiveDate,
    ) -> Self {
        Self {
            customer_id: customer_id.into(),
            ended_at,
            outcome: outcome.into(),
            subscription_id: subscription_id.into(),
            trial_end,
            trial_offer_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TrialEndedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer_id")?;
        let field_1 = fields.required("ended_at")?;
        let field_2 = fields.required("outcome")?;
        let field_3 = fields.required("subscription_id")?;
        let field_4 = fields.required("trial_end")?;
        let field_5 = fields.optional("trial_offer_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer_id: field_0,
            ended_at: field_1,
            outcome: field_2,
            subscription_id: field_3,
            trial_end: field_4,
            trial_offer_id: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TrialEndedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer_id", &self.customer_id)?;
        out.put("ended_at", &self.ended_at)?;
        out.put("outcome", &self.outcome)?;
        out.put("subscription_id", &self.subscription_id)?;
        out.put("trial_end", &self.trial_end)?;
        crate::models::codec::put_some(out, "trial_offer_id", &self.trial_offer_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TrialEndedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TrialEndedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
