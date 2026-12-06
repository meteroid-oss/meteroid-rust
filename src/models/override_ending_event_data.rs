// this file is @generated
use super::{customer_ref::CustomerRef, entitlement_id::EntitlementId, feature_ref::FeatureRef};

/// A customer or resource override with an end ends within a week
/// (`entitlement.override_ending_soon`) or has ended (`entitlement.override_ended`), once per end.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OverrideEndingEventData {
    pub customer: CustomerRef,

    pub effect: String,

    /// The override, as `/customers/{id}/entitlement-overrides/{id}` names it across its edits.
    pub entitlement_override: EntitlementId,

    pub feature: FeatureRef,

    pub reason: Option<String>,

    /// The stored resource it overrides; absent for the whole customer.
    pub resource: Option<String>,

    pub valid_until: chrono::DateTime<chrono::Utc>,

    pub value: std::collections::HashMap<String, serde_json::Value>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OverrideEndingEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        effect: impl Into<String>,
        entitlement_override: impl Into<EntitlementId>,
        feature: FeatureRef,
        valid_until: chrono::DateTime<chrono::Utc>,
        value: std::collections::HashMap<String, serde_json::Value>,
    ) -> Self {
        Self {
            customer,
            effect: effect.into(),
            entitlement_override: entitlement_override.into(),
            feature,
            reason: None,
            resource: None,
            valid_until,
            value,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OverrideEndingEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("effect")?;
        let field_2 = fields.required("entitlement_override")?;
        let field_3 = fields.required("feature")?;
        let field_4 = fields.optional("reason")?;
        let field_5 = fields.optional("resource")?;
        let field_6 = fields.required("valid_until")?;
        let field_7 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            effect: field_1,
            entitlement_override: field_2,
            feature: field_3,
            reason: field_4,
            resource: field_5,
            valid_until: field_6,
            value: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OverrideEndingEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("effect", &self.effect)?;
        out.put("entitlement_override", &self.entitlement_override)?;
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        out.put("valid_until", &self.valid_until)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OverrideEndingEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OverrideEndingEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
