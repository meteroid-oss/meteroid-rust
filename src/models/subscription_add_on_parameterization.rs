// this file is @generated
use super::billing_period_enum::BillingPeriodEnum;

#[derive(Clone, Debug, PartialEq)]
pub struct SubscriptionAddOnParameterization {
    pub billing_period: Option<Option<BillingPeriodEnum>>,

    pub committed_capacity: Option<Option<i64>>,

    pub initial_slot_count: Option<Option<i32>>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionAddOnParameterization {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            billing_period: None,
            committed_capacity: None,
            initial_slot_count: None,
            r#type: "PARAMETERIZATION".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `billing_period`.
    #[must_use]
    pub fn billing_period(mut self, billing_period: impl Into<BillingPeriodEnum>) -> Self {
        self.billing_period = Some(Some(billing_period.into()));
        self
    }

    /// Sends `billing_period` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing_period(mut self) -> Self {
        self.billing_period = Some(None);
        self
    }

    /// Sets `committed_capacity`.
    #[must_use]
    pub fn committed_capacity(mut self, committed_capacity: impl Into<i64>) -> Self {
        self.committed_capacity = Some(Some(committed_capacity.into()));
        self
    }

    /// Sends `committed_capacity` as `null`, clearing it.
    #[must_use]
    pub fn clear_committed_capacity(mut self) -> Self {
        self.committed_capacity = Some(None);
        self
    }

    /// Sets `initial_slot_count`.
    #[must_use]
    pub fn initial_slot_count(mut self, initial_slot_count: impl Into<i32>) -> Self {
        self.initial_slot_count = Some(Some(initial_slot_count.into()));
        self
    }

    /// Sends `initial_slot_count` as `null`, clearing it.
    #[must_use]
    pub fn clear_initial_slot_count(mut self) -> Self {
        self.initial_slot_count = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SubscriptionAddOnParameterization {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("billing_period")?;
        let field_1 = fields.nullable("committed_capacity")?;
        let field_2 = fields.nullable("initial_slot_count")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_period: field_0,
            committed_capacity: field_1,
            initial_slot_count: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionAddOnParameterization {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "billing_period", &self.billing_period)?;
        crate::models::codec::put_some(out, "committed_capacity", &self.committed_capacity)?;
        crate::models::codec::put_some(out, "initial_slot_count", &self.initial_slot_count)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionAddOnParameterization {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionAddOnParameterization {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `PARAMETERIZATION`.
impl Default for SubscriptionAddOnParameterization {
    fn default() -> Self {
        Self {
            billing_period: Default::default(),
            committed_capacity: Default::default(),
            initial_slot_count: Default::default(),
            r#type: "PARAMETERIZATION".into(),
            extra: serde_json::Map::new(),
        }
    }
}
