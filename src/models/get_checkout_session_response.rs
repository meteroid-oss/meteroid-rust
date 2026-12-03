// this file is @generated
use super::checkout_session::CheckoutSession;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GetCheckoutSessionResponse {
    pub session: CheckoutSession,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl GetCheckoutSessionResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(session: CheckoutSession) -> Self {
        Self {
            session,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for GetCheckoutSessionResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("session")?;
        let rest = fields.rest()?;
        Ok(Self {
            session: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for GetCheckoutSessionResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("session", &self.session)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for GetCheckoutSessionResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for GetCheckoutSessionResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
