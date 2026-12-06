// this file is @generated
use super::subscription_id::SubscriptionId;

/// A subscription named by another resource.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionRef {
    /// The integrator's own id of the subscription; paths take it in place of the id.
    pub external_id: Option<String>,

    /// The subscription's id.
    pub id: SubscriptionId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<SubscriptionId>) -> Self {
        Self {
            external_id: None,
            id: id.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("external_id")?;
        let field_1 = fields.required("id")?;
        let rest = fields.rest()?;
        Ok(Self {
            external_id: field_0,
            id: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        out.put("id", &self.id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
