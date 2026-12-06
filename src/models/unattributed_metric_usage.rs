// this file is @generated
use super::{metric_ref::MetricRef, subscription_ref::SubscriptionRef};

/// A stretch of a metric's usage no subscription bills.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UnattributedMetricUsage {
    /// The stretch's start, inclusive.
    pub from: chrono::DateTime<chrono::Utc>,

    /// The metric.
    pub metric: MetricRef,

    /// The metric's name.
    pub name: String,

    /// The usage no subscription bills, aggregated as the metric aggregates.
    pub quantity: rust_decimal::Decimal,

    /// The subscriptions for a resource pricing the metric then, none of whose resources the
    /// usage is attributed to.
    pub subscriptions: Vec<SubscriptionRef>,

    /// The stretch's end, exclusive.
    pub to: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UnattributedMetricUsage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        from: chrono::DateTime<chrono::Utc>,
        metric: MetricRef,
        name: impl Into<String>,
        quantity: rust_decimal::Decimal,
        subscriptions: Vec<SubscriptionRef>,
        to: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            from,
            metric,
            name: name.into(),
            quantity,
            subscriptions,
            to,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UnattributedMetricUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("from")?;
        let field_1 = fields.required("metric")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.required("quantity")?;
        let field_4 = fields.required("subscriptions")?;
        let field_5 = fields.required("to")?;
        let rest = fields.rest()?;
        Ok(Self {
            from: field_0,
            metric: field_1,
            name: field_2,
            quantity: field_3,
            subscriptions: field_4,
            to: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UnattributedMetricUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("from", &self.from)?;
        out.put("metric", &self.metric)?;
        out.put("name", &self.name)?;
        out.put("quantity", &self.quantity)?;
        out.put("subscriptions", &self.subscriptions)?;
        out.put("to", &self.to)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UnattributedMetricUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UnattributedMetricUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
