// this file is @generated
use super::invoice_line_usage_breakdown_item::InvoiceLineUsageBreakdownItem;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceLineUsageBreakdown {
    /// Largest amount first. Past 99 values, the rest are summed in one last item flagged `others`.
    pub items: Vec<InvoiceLineUsageBreakdownItem>,

    /// The event property the usage is broken down by, e.g. `project_id`.
    pub key: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceLineUsageBreakdown {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(items: Vec<InvoiceLineUsageBreakdownItem>, key: impl Into<String>) -> Self {
        Self {
            items,
            key: key.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceLineUsageBreakdown {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("items")?;
        let field_1 = fields.required("key")?;
        let rest = fields.rest()?;
        Ok(Self {
            items: field_0,
            key: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceLineUsageBreakdown {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("items", &self.items)?;
        out.put("key", &self.key)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceLineUsageBreakdown {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceLineUsageBreakdown {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
