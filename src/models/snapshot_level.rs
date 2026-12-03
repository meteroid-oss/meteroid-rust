// this file is @generated
use super::{
    entitlement_check_reason::EntitlementCheckReason,
    entitlement_contribution::EntitlementContribution, entitlement_value::EntitlementValue,
    feature_policy::FeaturePolicy,
};

/// A feature at one level, as the snapshot reads it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SnapshotLevel {
    pub deciding_subscription_id: Option<String>,

    /// The level's resource type code, e.g. `site`; absent for the customer level.
    pub level: Option<String>,

    /// The row that set the value, with its source's name; absent without a value.
    pub origin: Option<EntitlementContribution>,

    /// `""` for the customer, else `<type code>=<key value>`.
    pub path: String,

    pub policy: FeaturePolicy,

    /// `RESOURCE_REQUIRED` or `NOT_SUBSCRIBED` when the level needs another resource.
    pub reason: Option<EntitlementCheckReason>,

    /// A limit counted from a credit balance: the balance, never below 0.
    pub remaining: Option<rust_decimal::Decimal>,

    pub reset_at: Option<chrono::DateTime<chrono::Utc>>,

    pub used: Option<rust_decimal::Decimal>,

    /// Absent without a value: see `reason`; else nothing is imposed, or on the feature's own
    /// level, it is not entitled.
    pub value: Option<EntitlementValue>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SnapshotLevel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(path: impl Into<String>, policy: FeaturePolicy) -> Self {
        Self {
            deciding_subscription_id: None,
            level: None,
            origin: None,
            path: path.into(),
            policy,
            reason: None,
            remaining: None,
            reset_at: None,
            used: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SnapshotLevel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("deciding_subscription_id")?;
        let field_1 = fields.optional("level")?;
        let field_2 = fields.optional("origin")?;
        let field_3 = fields.required("path")?;
        let field_4 = fields.required("policy")?;
        let field_5 = fields.optional("reason")?;
        let field_6 = fields.optional("remaining")?;
        let field_7 = fields.optional("reset_at")?;
        let field_8 = fields.optional("used")?;
        let field_9 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            deciding_subscription_id: field_0,
            level: field_1,
            origin: field_2,
            path: field_3,
            policy: field_4,
            reason: field_5,
            remaining: field_6,
            reset_at: field_7,
            used: field_8,
            value: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SnapshotLevel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(
            out,
            "deciding_subscription_id",
            &self.deciding_subscription_id,
        )?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "origin", &self.origin)?;
        out.put("path", &self.path)?;
        out.put("policy", &self.policy)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "reset_at", &self.reset_at)?;
        crate::models::codec::put_some(out, "used", &self.used)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SnapshotLevel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SnapshotLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
