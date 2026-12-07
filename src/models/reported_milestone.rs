// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ReportedMilestone {
    pub code: String,

    /// False when the customer had already reached it: the first stamp is kept.
    pub created: bool,

    pub reached_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ReportedMilestone {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        created: bool,
        reached_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            code: code.into(),
            created,
            reached_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ReportedMilestone {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("created")?;
        let field_2 = fields.required("reached_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            created: field_1,
            reached_at: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ReportedMilestone {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("created", &self.created)?;
        out.put("reached_at", &self.reached_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ReportedMilestone {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ReportedMilestone {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
