// this file is @generated
use super::{licensing_endpoints::LicensingEndpoints, signing_key::SigningKey};

/// What an installation verifies licenses with and talks to. The keys are few (the active one,
/// then those rotated out): a resource, not a paged list.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SigningKeys {
    /// The public endpoints installations talk to.
    pub endpoints: LicensingEndpoints,

    /// The active key first. The first key is created on first issue.
    pub keys: Vec<SigningKey>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SigningKeys {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(endpoints: LicensingEndpoints, keys: Vec<SigningKey>) -> Self {
        Self {
            endpoints,
            keys,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SigningKeys {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("endpoints")?;
        let field_1 = fields.required("keys")?;
        let rest = fields.rest()?;
        Ok(Self {
            endpoints: field_0,
            keys: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SigningKeys {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("endpoints", &self.endpoints)?;
        out.put("keys", &self.keys)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SigningKeys {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SigningKeys {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
