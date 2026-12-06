// this file is @generated

/// The subscription's dates. Days are ISO 8601 dates, moments RFC 3339.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Dates {
    /// When it was first activated (its start, its checkout or a manual activation); absent
    /// before.
    pub activated_at: Option<chrono::DateTime<chrono::Utc>>,

    /// When it is billed from: its start, after a free trial.
    pub billing_start_date: Option<chrono::NaiveDate>,

    /// When it ends, the `end_date` it holds; none: until cancelled.
    pub end_date: Option<chrono::NaiveDate>,

    /// When it ended (cancelled, completed).
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,

    /// When its benefits start, a trial included: the `start_date` it was created with, a UTC
    /// day.
    pub start_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Dates {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(start_date: chrono::NaiveDate) -> Self {
        Self {
            activated_at: None,
            billing_start_date: None,
            end_date: None,
            ended_at: None,
            start_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Dates {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activated_at")?;
        let field_1 = fields.optional("billing_start_date")?;
        let field_2 = fields.optional("end_date")?;
        let field_3 = fields.optional("ended_at")?;
        let field_4 = fields.required("start_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            activated_at: field_0,
            billing_start_date: field_1,
            end_date: field_2,
            ended_at: field_3,
            start_date: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Dates {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activated_at", &self.activated_at)?;
        crate::models::codec::put_some(out, "billing_start_date", &self.billing_start_date)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "ended_at", &self.ended_at)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Dates {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Dates {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
