// this file is @generated
use super::{timeline_entry::TimelineEntry, timeline_invoice::TimelineInvoice};

/// A subscription's timeline written again over a change.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TimelineEffect {
    pub entries: Vec<TimelineEntry>,

    /// The same with the change.
    pub invoices_after: Vec<TimelineInvoice>,

    /// The invoices ahead without the change, fixed fees before tax and credits.
    pub invoices_before: Vec<TimelineInvoice>,

    pub total_after: i64,

    pub total_before: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineEffect {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        entries: Vec<TimelineEntry>,
        invoices_after: Vec<TimelineInvoice>,
        invoices_before: Vec<TimelineInvoice>,
        total_after: i64,
        total_before: i64,
    ) -> Self {
        Self {
            entries,
            invoices_after,
            invoices_before,
            total_after,
            total_before,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TimelineEffect {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("entries")?;
        let field_1 = fields.required("invoices_after")?;
        let field_2 = fields.required("invoices_before")?;
        let field_3 = fields.required("total_after")?;
        let field_4 = fields.required("total_before")?;
        let rest = fields.rest()?;
        Ok(Self {
            entries: field_0,
            invoices_after: field_1,
            invoices_before: field_2,
            total_after: field_3,
            total_before: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineEffect {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("entries", &self.entries)?;
        out.put("invoices_after", &self.invoices_after)?;
        out.put("invoices_before", &self.invoices_before)?;
        out.put("total_after", &self.total_after)?;
        out.put("total_before", &self.total_before)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineEffect {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineEffect {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
