// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProjectedLine {
    /// Minor units.
    pub amount: i64,

    /// Exclusive.
    pub end_date: chrono::NaiveDate,

    pub name: String,

    pub start_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ProjectedLine {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        end_date: chrono::NaiveDate,
        name: impl Into<String>,
        start_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            amount,
            end_date,
            name: name.into(),
            start_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ProjectedLine {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("end_date")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.required("start_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            end_date: field_1,
            name: field_2,
            start_date: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ProjectedLine {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("end_date", &self.end_date)?;
        out.put("name", &self.name)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ProjectedLine {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ProjectedLine {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
