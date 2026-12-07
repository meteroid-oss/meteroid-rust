// this file is @generated
use super::timeline_op::TimelineOp;

#[derive(Clone, Debug, PartialEq)]
pub struct TimelineEdit {
    /// How far the projection of a preview reads, 1 to 60 months; 12 by default.
    pub months: Option<Option<i32>>,

    pub ops: Vec<TimelineOp>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineEdit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(ops: Vec<TimelineOp>) -> Self {
        Self {
            months: None,
            ops,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `months`.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(Some(months.into()));
        self
    }

    /// Sends `months` as `null`, clearing it.
    #[must_use]
    pub fn clear_months(mut self) -> Self {
        self.months = Some(None);
        self
    }
}

impl crate::models::codec::Decode for TimelineEdit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("months")?;
        let field_1 = fields.required("ops")?;
        let rest = fields.rest()?;
        Ok(Self {
            months: field_0,
            ops: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineEdit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "months", &self.months)?;
        out.put("ops", &self.ops)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineEdit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineEdit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
