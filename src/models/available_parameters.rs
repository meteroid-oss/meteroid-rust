// this file is @generated
use super::billing_period_enum::BillingPeriodEnum;

#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct AvailableParameters {
    /// Map of component_id -> available billing periods (e.g., "MONTHLY", "ANNUAL")
    pub billing_periods: Option<std::collections::HashMap<String, Vec<BillingPeriodEnum>>>,

    /// Map of component_id -> available capacity values
    pub capacity_thresholds: Option<std::collections::HashMap<String, Vec<i64>>>,

    /// List of component_ids that support slot parametrization (initial slot count)
    pub slot_components: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AvailableParameters {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            billing_periods: None,
            capacity_thresholds: None,
            slot_components: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AvailableParameters {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("billing_periods")?;
        let field_1 = fields.optional("capacity_thresholds")?;
        let field_2 = fields.optional("slot_components")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_periods: field_0,
            capacity_thresholds: field_1,
            slot_components: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AvailableParameters {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "billing_periods", &self.billing_periods)?;
        crate::models::codec::put_some(out, "capacity_thresholds", &self.capacity_thresholds)?;
        crate::models::codec::put_some(out, "slot_components", &self.slot_components)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AvailableParameters {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AvailableParameters {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
