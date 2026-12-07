// this file is @generated
use super::projected_invoice::ProjectedInvoice;

/// The invoices the subscription's facts bill after today, fixed fees before tax and credits;
/// usage to come is not projected.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProjectionOut {
    /// How far it reads, exclusive.
    pub end_date: chrono::NaiveDate,

    pub invoices: Vec<ProjectedInvoice>,

    /// Minor units: the contract value up to `until`.
    pub total: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ProjectionOut {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(end_date: chrono::NaiveDate, invoices: Vec<ProjectedInvoice>, total: i64) -> Self {
        Self {
            end_date,
            invoices,
            total,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ProjectionOut {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("end_date")?;
        let field_1 = fields.required("invoices")?;
        let field_2 = fields.required("total")?;
        let rest = fields.rest()?;
        Ok(Self {
            end_date: field_0,
            invoices: field_1,
            total: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ProjectionOut {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("end_date", &self.end_date)?;
        out.put("invoices", &self.invoices)?;
        out.put("total", &self.total)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ProjectionOut {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ProjectionOut {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
