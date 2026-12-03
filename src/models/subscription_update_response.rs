// this file is @generated
use super::subscription_details::SubscriptionDetails;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionUpdateResponse {
    pub subscription: SubscriptionDetails,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionUpdateResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(subscription: SubscriptionDetails) -> Self {
        Self {
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionUpdateResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            subscription: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionUpdateResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionUpdateResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionUpdateResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
