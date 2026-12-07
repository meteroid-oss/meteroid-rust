// this file is @generated
use super::projected_line::ProjectedLine;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProjectedInvoice {
    pub date: chrono::NaiveDate,

    pub lines: Vec<ProjectedLine>,

    /// Minor units, before tax and credits.
    pub total: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ProjectedInvoice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(date: chrono::NaiveDate, lines: Vec<ProjectedLine>, total: i64) -> Self {
        Self {
            date,
            lines,
            total,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ProjectedInvoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("date")?;
        let field_1 = fields.required("lines")?;
        let field_2 = fields.required("total")?;
        let rest = fields.rest()?;
        Ok(Self {
            date: field_0,
            lines: field_1,
            total: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ProjectedInvoice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("date", &self.date)?;
        out.put("lines", &self.lines)?;
        out.put("total", &self.total)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ProjectedInvoice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ProjectedInvoice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
