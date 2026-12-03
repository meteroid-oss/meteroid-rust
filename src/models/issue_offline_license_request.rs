// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct IssueOfflineLicenseRequest {
    /// The installation's id as it reports it, up to 255 characters without spaces: the license
    /// names it (`aud`) and stays bound to it. Without one, the license is not tied to one.
    pub instance_id: Option<Option<String>>,

    /// Lifetime of the offline license, 1 to 400 days.
    pub valid_days: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IssueOfflineLicenseRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(valid_days: i32) -> Self {
        Self {
            instance_id: None,
            valid_days,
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
}

impl crate::models::codec::Decode for IssueOfflineLicenseRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("instance_id")?;
        let field_1 = fields.required("valid_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            instance_id: field_0,
            valid_days: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IssueOfflineLicenseRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "instance_id", &self.instance_id)?;
        out.put("valid_days", &self.valid_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IssueOfflineLicenseRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IssueOfflineLicenseRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
