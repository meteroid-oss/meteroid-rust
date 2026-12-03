// this file is @generated
use super::limit_counted_by::LimitCountedBy;

/// How a `LIMIT` feature is counted.
#[derive(Clone, Debug, PartialEq)]
pub struct FeatureLimitSpec {
    pub counted_by: LimitCountedBy,

    /// `CREDITS` only.
    pub credit_unit_id: Option<String>,

    pub metric_id: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FeatureLimitSpec {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(counted_by: impl Into<LimitCountedBy>) -> Self {
        Self {
            counted_by: counted_by.into(),
            credit_unit_id: None,
            metric_id: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `credit_unit_id`.
    #[must_use]
    pub fn credit_unit_id(mut self, credit_unit_id: impl Into<String>) -> Self {
        self.credit_unit_id = Some(credit_unit_id.into());
        self
    }

    /// Sets `metric_id`.
    #[must_use]
    pub fn metric_id(mut self, metric_id: impl Into<String>) -> Self {
        self.metric_id = Some(metric_id.into());
        self
    }
}

impl crate::models::codec::Decode for FeatureLimitSpec {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("counted_by")?;
        let field_1 = fields.optional("credit_unit_id")?;
        let field_2 = fields.optional("metric_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            counted_by: field_0,
            credit_unit_id: field_1,
            metric_id: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FeatureLimitSpec {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("counted_by", &self.counted_by)?;
        crate::models::codec::put_some(out, "credit_unit_id", &self.credit_unit_id)?;
        crate::models::codec::put_some(out, "metric_id", &self.metric_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FeatureLimitSpec {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FeatureLimitSpec {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
