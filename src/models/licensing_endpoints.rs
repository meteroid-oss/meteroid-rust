// this file is @generated

/// The public endpoints your installations talk to.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LicensingEndpoints {
    /// Where an installation activates a license with its activation code.
    pub activate_url: String,

    /// Where an installation reports usage events with its license credentials.
    pub events_url: String,

    /// The JWKS of the signing keys, to verify licenses with.
    pub jwks_url: String,

    /// Where an installation refreshes its license.
    pub refresh_url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LicensingEndpoints {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        activate_url: impl Into<String>,
        events_url: impl Into<String>,
        jwks_url: impl Into<String>,
        refresh_url: impl Into<String>,
    ) -> Self {
        Self {
            activate_url: activate_url.into(),
            events_url: events_url.into(),
            jwks_url: jwks_url.into(),
            refresh_url: refresh_url.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LicensingEndpoints {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("activate_url")?;
        let field_1 = fields.required("events_url")?;
        let field_2 = fields.required("jwks_url")?;
        let field_3 = fields.required("refresh_url")?;
        let rest = fields.rest()?;
        Ok(Self {
            activate_url: field_0,
            events_url: field_1,
            jwks_url: field_2,
            refresh_url: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LicensingEndpoints {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("activate_url", &self.activate_url)?;
        out.put("events_url", &self.events_url)?;
        out.put("jwks_url", &self.jwks_url)?;
        out.put("refresh_url", &self.refresh_url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LicensingEndpoints {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LicensingEndpoints {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
