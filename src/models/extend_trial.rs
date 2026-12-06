// this file is @generated

/// A trial's new end, later than its current one: a day, or days added to its end. One of the two.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtendTrial {
    /// Days added to the current end, at least one.
    pub days: Option<Option<i32>>,

    /// The new end, exclusive.
    pub end_date: Option<Option<chrono::NaiveDate>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ExtendTrial {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            days: None,
            end_date: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `days`.
    #[must_use]
    pub fn days(mut self, days: impl Into<i32>) -> Self {
        self.days = Some(Some(days.into()));
        self
    }

    /// Sends `days` as `null`, clearing it.
    #[must_use]
    pub fn clear_days(mut self) -> Self {
        self.days = Some(None);
        self
    }

    /// Sets `end_date`.
    #[must_use]
    pub fn end_date(mut self, end_date: impl Into<chrono::NaiveDate>) -> Self {
        self.end_date = Some(Some(end_date.into()));
        self
    }

    /// Sends `end_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_end_date(mut self) -> Self {
        self.end_date = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ExtendTrial {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("days")?;
        let field_1 = fields.nullable("end_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            days: field_0,
            end_date: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ExtendTrial {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "days", &self.days)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ExtendTrial {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ExtendTrial {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
