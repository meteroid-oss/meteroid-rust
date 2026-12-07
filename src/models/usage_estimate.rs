// this file is @generated
use super::{event_cost::EventCost, metric_fee_estimate::MetricFeeEstimate};

/// What an event would add to the subscription's next invoice, were it ingested now.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageEstimate {
    /// False when a metric's fee could not be estimated: `totals` then leaves it out.
    pub complete: bool,

    /// When the usage it adds to was read.
    pub computed_at: chrono::DateTime<chrono::Utc>,

    /// The metrics that would bill it; empty when none would: filtered out, outside the
    /// subscription's scope, or nothing invoiced (a subscription cancelled or paused). Empty means
    /// "not billed", not "free".
    pub metrics: Vec<MetricFeeEstimate>,

    /// The time the event is priced at.
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// The metrics' fees added up, per currency or credit unit.
    pub totals: Vec<EventCost>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageEstimate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        complete: bool,
        computed_at: chrono::DateTime<chrono::Utc>,
        metrics: Vec<MetricFeeEstimate>,
        timestamp: chrono::DateTime<chrono::Utc>,
        totals: Vec<EventCost>,
    ) -> Self {
        Self {
            complete,
            computed_at,
            metrics,
            timestamp,
            totals,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageEstimate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("complete")?;
        let field_1 = fields.required("computed_at")?;
        let field_2 = fields.required("metrics")?;
        let field_3 = fields.required("timestamp")?;
        let field_4 = fields.required("totals")?;
        let rest = fields.rest()?;
        Ok(Self {
            complete: field_0,
            computed_at: field_1,
            metrics: field_2,
            timestamp: field_3,
            totals: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageEstimate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("complete", &self.complete)?;
        out.put("computed_at", &self.computed_at)?;
        out.put("metrics", &self.metrics)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("totals", &self.totals)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageEstimate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageEstimate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
