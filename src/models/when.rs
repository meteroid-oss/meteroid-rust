// this file is @generated
use super::when_type::WhenType;

/// When a change takes effect: a plan change, an amendment or a level move now or at the period's
/// end, a downgrade of plan or level at the period's end only; a cancellation also on a date. A
/// `when` the change cannot take is refused (`422 when_refused`).
#[derive(Clone, Debug, PartialEq)]
pub struct When {
    /// The day it takes effect, with `type: date` only (required then).
    pub date: Option<Option<chrono::NaiveDate>>,

    /// When it takes effect.
    pub r#type: WhenType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl When {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(r#type: impl Into<WhenType>) -> Self {
        Self {
            date: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `date`.
    #[must_use]
    pub fn date(mut self, date: impl Into<chrono::NaiveDate>) -> Self {
        self.date = Some(Some(date.into()));
        self
    }

    /// Sends `date` as `null`, clearing it.
    #[must_use]
    pub fn clear_date(mut self) -> Self {
        self.date = Some(None);
        self
    }
}

impl crate::models::codec::Decode for When {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("date")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            date: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for When {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "date", &self.date)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for When {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for When {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
