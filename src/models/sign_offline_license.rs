// this file is @generated

/// An offline license to sign from an existing license.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignOfflineLicense {
    /// The installation's id as it reports it: the license names it and stays bound to it. A
    /// license bound already is signed for its installation only.
    pub instance_id: Option<Option<String>>,

    /// The signed license's lifetime, 1 to 400 days.
    pub validity_days: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SignOfflineLicense {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            instance_id: None,
            validity_days: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `instance_id`.
    #[must_use]
    pub fn instance_id(mut self, instance_id: impl Into<String>) -> Self {
        self.instance_id = Some(Some(instance_id.into()));
        self
    }

    /// Sends `instance_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_instance_id(mut self) -> Self {
        self.instance_id = Some(None);
        self
    }

    /// Sets `validity_days`.
    #[must_use]
    pub fn validity_days(mut self, validity_days: impl Into<i32>) -> Self {
        self.validity_days = Some(Some(validity_days.into()));
        self
    }

    /// Sends `validity_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_validity_days(mut self) -> Self {
        self.validity_days = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SignOfflineLicense {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("instance_id")?;
        let field_1 = fields.nullable("validity_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            instance_id: field_0,
            validity_days: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SignOfflineLicense {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "instance_id", &self.instance_id)?;
        crate::models::codec::put_some(out, "validity_days", &self.validity_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SignOfflineLicense {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SignOfflineLicense {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
