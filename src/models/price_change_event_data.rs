// this file is @generated
use super::{customer_ref::CustomerRef, price_change::PriceChange, subscription::Subscription};

/// A rollout's price change on a subscription: written on it to apply on its date
/// (`subscription.price_change.scheduled`), in force (`.applied`), or withdrawn before it
/// (`.withdrawn`; a ramp withdrawn after its first step stays at that step's prices).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PriceChangeEventData {
    pub customer: CustomerRef,

    pub occurred_at: chrono::DateTime<chrono::Utc>,

    pub price_change: PriceChange,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceChangeEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        occurred_at: chrono::DateTime<chrono::Utc>,
        price_change: PriceChange,
        subscription: Subscription,
    ) -> Self {
        Self {
            customer,
            occurred_at,
            price_change,
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PriceChangeEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("occurred_at")?;
        let field_2 = fields.required("price_change")?;
        let field_3 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            occurred_at: field_1,
            price_change: field_2,
            subscription: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceChangeEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("occurred_at", &self.occurred_at)?;
        out.put("price_change", &self.price_change)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceChangeEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceChangeEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
