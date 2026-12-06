// this file is @generated
use super::{edition::Edition, me_license::MeLicense};

/// The instance serving the API.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeInstance {
    pub edition: Edition,

    /// A self-hosted Enterprise instance's license; absent in the other editions.
    pub license: Option<MeLicense>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeInstance {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(edition: impl Into<Edition>) -> Self {
        Self {
            edition: edition.into(),
            license: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MeInstance {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("edition")?;
        let field_1 = fields.optional("license")?;
        let rest = fields.rest()?;
        Ok(Self {
            edition: field_0,
            license: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MeInstance {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("edition", &self.edition)?;
        crate::models::codec::put_some(out, "license", &self.license)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeInstance {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeInstance {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
