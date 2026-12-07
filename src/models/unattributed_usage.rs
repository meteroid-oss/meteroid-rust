// this file is @generated
use super::unattributed_metric_usage::UnattributedMetricUsage;

/// A customer's usage over `[from, to)` that no subscription bills.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UnattributedUsage {
    /// The start, inclusive.
    pub from: chrono::DateTime<chrono::Utc>,

    /// The stretches of usage no subscription bills, by metric.
    pub metrics: Vec<UnattributedMetricUsage>,

    /// The end, exclusive.
    pub to: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UnattributedUsage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        from: chrono::DateTime<chrono::Utc>,
        metrics: Vec<UnattributedMetricUsage>,
        to: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            from,
            metrics,
            to,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UnattributedUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("from")?;
        let field_1 = fields.required("metrics")?;
        let field_2 = fields.required("to")?;
        let rest = fields.rest()?;
        Ok(Self {
            from: field_0,
            metrics: field_1,
            to: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UnattributedUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("from", &self.from)?;
        out.put("metrics", &self.metrics)?;
        out.put("to", &self.to)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UnattributedUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UnattributedUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
