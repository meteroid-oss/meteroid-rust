// this file is @generated
use super::license::License;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IssueLicenseResponse {
    /// Online: one-time code the customer enters in their installation to activate the license.
    /// Ephemeral: the reusable code, e.g. a CI secret.
    pub activation_code: Option<String>,

    pub license: License,

    /// Offline: the signed license (a JWT) to install in the installation.
    pub offline_license: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IssueLicenseResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(license: License) -> Self {
        Self {
            activation_code: None,
            license,
            offline_license: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for IssueLicenseResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activation_code")?;
        let field_1 = fields.required("license")?;
        let field_2 = fields.optional("offline_license")?;
        let rest = fields.rest()?;
        Ok(Self {
            activation_code: field_0,
            license: field_1,
            offline_license: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IssueLicenseResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activation_code", &self.activation_code)?;
        out.put("license", &self.license)?;
        crate::models::codec::put_some(out, "offline_license", &self.offline_license)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IssueLicenseResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IssueLicenseResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
