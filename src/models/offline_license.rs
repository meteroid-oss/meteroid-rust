// this file is @generated
use super::license::License;

/// A signed license for an air-gapped installation, and the license it was signed from.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfflineLicense {
    /// The license it was signed from.
    pub license: License,

    /// The signed license (a JWT) to install.
    pub offline_license: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfflineLicense {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(license: License, offline_license: impl Into<String>) -> Self {
        Self {
            license,
            offline_license: offline_license.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfflineLicense {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("license")?;
        let field_1 = fields.required("offline_license")?;
        let rest = fields.rest()?;
        Ok(Self {
            license: field_0,
            offline_license: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfflineLicense {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("license", &self.license)?;
        out.put("offline_license", &self.offline_license)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfflineLicense {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfflineLicense {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
