// this file is @generated
use super::{customer_id::CustomerId, quote_id::QuoteId, subscription_id::SubscriptionId};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuoteEventData {
    pub customer_id: CustomerId,

    pub quote_id: QuoteId,

    pub subscription_id: Option<SubscriptionId>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer_id: impl Into<CustomerId>, quote_id: impl Into<QuoteId>) -> Self {
        Self {
            customer_id: customer_id.into(),
            quote_id: quote_id.into(),
            subscription_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer_id")?;
        let field_1 = fields.required("quote_id")?;
        let field_2 = fields.optional("subscription_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer_id: field_0,
            quote_id: field_1,
            subscription_id: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer_id", &self.customer_id)?;
        out.put("quote_id", &self.quote_id)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
