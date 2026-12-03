// this file is @generated
use super::checkout_session::CheckoutSession;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ListCheckoutSessionsResponse {
    pub sessions: Vec<CheckoutSession>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ListCheckoutSessionsResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(sessions: Vec<CheckoutSession>) -> Self {
        Self {
            sessions,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ListCheckoutSessionsResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("sessions")?;
        let rest = fields.rest()?;
        Ok(Self {
            sessions: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ListCheckoutSessionsResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("sessions", &self.sessions)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ListCheckoutSessionsResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ListCheckoutSessionsResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
