// this file is @generated
use super::{cost_bucket::CostBucket, granularity::Granularity, metric_ref::MetricRef};

/// A metric's usage and cost per bucket over `[from, to)`, cut at UTC boundaries, within the
/// billing periods pricing it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageCosts {
    /// The buckets, oldest first.
    pub buckets: Vec<CostBucket>,

    /// The start, inclusive.
    pub from: chrono::DateTime<chrono::Utc>,

    /// How long each bucket is.
    pub granularity: Granularity,

    /// The metric.
    pub metric: MetricRef,

    /// The end, exclusive.
    pub to: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageCosts {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        buckets: Vec<CostBucket>,
        from: chrono::DateTime<chrono::Utc>,
        granularity: impl Into<Granularity>,
        metric: MetricRef,
        to: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            buckets,
            from,
            granularity: granularity.into(),
            metric,
            to,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageCosts {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("buckets")?;
        let field_1 = fields.required("from")?;
        let field_2 = fields.required("granularity")?;
        let field_3 = fields.required("metric")?;
        let field_4 = fields.required("to")?;
        let rest = fields.rest()?;
        Ok(Self {
            buckets: field_0,
            from: field_1,
            granularity: field_2,
            metric: field_3,
            to: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageCosts {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("buckets", &self.buckets)?;
        out.put("from", &self.from)?;
        out.put("granularity", &self.granularity)?;
        out.put("metric", &self.metric)?;
        out.put("to", &self.to)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageCosts {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageCosts {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
