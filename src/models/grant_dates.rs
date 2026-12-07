// this file is @generated

/// A grant's dates on the subscription.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GrantDates {
    /// Exclusive; null when it lasts as long as the subscription or counts invoices.
    pub end_date: Option<chrono::NaiveDate>,

    /// Its first day.
    pub start_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl GrantDates {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(start_date: chrono::NaiveDate) -> Self {
        Self {
            end_date: None,
            start_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for GrantDates {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("end_date")?;
        let field_1 = fields.required("start_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            end_date: field_0,
            start_date: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for GrantDates {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("end_date", &self.end_date)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for GrantDates {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for GrantDates {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
