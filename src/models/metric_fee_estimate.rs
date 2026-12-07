// this file is @generated
use super::{event_cost::EventCost, metric_ref::MetricRef};

/// What one metric would bill for the event.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MetricFeeEstimate {
    /// What it adds to the next invoice, by currency or credit unit, before discounts and credits;
    /// absent with `quantity`.
    pub fees: Option<Vec<EventCost>>,

    /// The metric.
    pub metric: MetricRef,

    /// The metric's name.
    pub name: String,

    /// The billed units the event adds (0 without the property it sums, as metering counts it);
    /// absent when the metric does not add events up (max, latest, mean, unique count).
    pub quantity: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MetricFeeEstimate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(metric: MetricRef, name: impl Into<String>) -> Self {
        Self {
            fees: None,
            metric,
            name: name.into(),
            quantity: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MetricFeeEstimate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("fees")?;
        let field_1 = fields.required("metric")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.optional("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            fees: field_0,
            metric: field_1,
            name: field_2,
            quantity: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MetricFeeEstimate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "fees", &self.fees)?;
        out.put("metric", &self.metric)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MetricFeeEstimate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MetricFeeEstimate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
