// this file is @generated
use super::checkout_session_id::CheckoutSessionId;

/// The checkout session a subscription created to activate on checkout waits on.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionCheckout {
    /// The session's id: `GET /checkout-sessions/{id}` reads it, and
    /// `GET /checkout-sessions?subscription=` lists it.
    pub id: CheckoutSessionId,

    /// The hosted page the customer pays on, while they can.
    pub url: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionCheckout {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<CheckoutSessionId>) -> Self {
        Self {
            id: id.into(),
            url: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionCheckout {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("id")?;
        let field_1 = fields.optional("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            url: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionCheckout {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionCheckout {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionCheckout {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
