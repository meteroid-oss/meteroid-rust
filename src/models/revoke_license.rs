// this file is @generated

/// How a license is revoked; the body may be left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RevokeLicense {
    /// Stop at once: the installation drops its license on its next refresh. Otherwise it keeps
    /// working until it expires, and is not renewed. False by default.
    pub immediately: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RevokeLicense {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            immediately: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `immediately`.
    #[must_use]
    pub fn immediately(mut self, immediately: impl Into<bool>) -> Self {
        self.immediately = Some(immediately.into());
        self
    }
}

impl crate::models::codec::Decode for RevokeLicense {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("immediately")?;
        let rest = fields.rest()?;
        Ok(Self {
            immediately: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RevokeLicense {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "immediately", &self.immediately)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RevokeLicense {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RevokeLicense {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
