// this file is @generated

/// An invoice the timeline projects.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TimelineInvoice {
    pub date: chrono::NaiveDate,

    /// Minor units.
    pub total: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineInvoice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(date: chrono::NaiveDate, total: i64) -> Self {
        Self {
            date,
            total,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TimelineInvoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("date")?;
        let field_1 = fields.required("total")?;
        let rest = fields.rest()?;
        Ok(Self {
            date: field_0,
            total: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineInvoice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("date", &self.date)?;
        out.put("total", &self.total)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineInvoice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineInvoice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
