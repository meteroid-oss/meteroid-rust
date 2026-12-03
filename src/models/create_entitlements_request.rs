// this file is @generated
use super::entitlement_spec_request::EntitlementSpecRequest;

/// Entitlements already present on the entity are skipped, so the call can be replayed.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateEntitlementsRequest {
    pub entitlements: Vec<EntitlementSpecRequest>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateEntitlementsRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(entitlements: Vec<EntitlementSpecRequest>) -> Self {
        Self {
            entitlements,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreateEntitlementsRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("entitlements")?;
        let rest = fields.rest()?;
        Ok(Self {
            entitlements: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateEntitlementsRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("entitlements", &self.entitlements)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateEntitlementsRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateEntitlementsRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
