// this file is @generated
use super::{
    entitlement_check_reason::EntitlementCheckReason, entitlement_value::EntitlementValue,
    level_explain::LevelExplain,
};

/// A feature at one level of the path: the customer, or the resource the request names.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementLevelState {
    pub allowed: bool,

    pub deciding_subscription_id: Option<String>,

    pub explain: Option<LevelExplain>,

    /// Past the limit of a level that allows and bills.
    pub in_overage: bool,

    /// The level's resource type code, e.g. `site`; absent for the customer level.
    pub level: Option<String>,

    pub limit: Option<rust_decimal::Decimal>,

    pub near_limit: bool,

    /// `""` for the customer, else `<type code>=<key value>`.
    pub path: String,

    pub reason: Option<EntitlementCheckReason>,

    /// A limit counted from a credit balance: the balance, never below 0.
    pub remaining: Option<rust_decimal::Decimal>,

    pub reset_at: Option<chrono::DateTime<chrono::Utc>>,

    pub used: Option<rust_decimal::Decimal>,

    pub value: Option<EntitlementValue>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementLevelState {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(allowed: bool, in_overage: bool, near_limit: bool, path: impl Into<String>) -> Self {
        Self {
            allowed,
            deciding_subscription_id: None,
            explain: None,
            in_overage,
            level: None,
            limit: None,
            near_limit,
            path: path.into(),
            reason: None,
            remaining: None,
            reset_at: None,
            used: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementLevelState {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("allowed")?;
        let field_1 = fields.optional("deciding_subscription_id")?;
        let field_2 = fields.optional("explain")?;
        let field_3 = fields.required("in_overage")?;
        let field_4 = fields.optional("level")?;
        let field_5 = fields.optional("limit")?;
        let field_6 = fields.required("near_limit")?;
        let field_7 = fields.required("path")?;
        let field_8 = fields.optional("reason")?;
        let field_9 = fields.optional("remaining")?;
        let field_10 = fields.optional("reset_at")?;
        let field_11 = fields.optional("used")?;
        let field_12 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            allowed: field_0,
            deciding_subscription_id: field_1,
            explain: field_2,
            in_overage: field_3,
            level: field_4,
            limit: field_5,
            near_limit: field_6,
            path: field_7,
            reason: field_8,
            remaining: field_9,
            reset_at: field_10,
            used: field_11,
            value: field_12,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementLevelState {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("allowed", &self.allowed)?;
        crate::models::codec::put_some(
            out,
            "deciding_subscription_id",
            &self.deciding_subscription_id,
        )?;
        crate::models::codec::put_some(out, "explain", &self.explain)?;
        out.put("in_overage", &self.in_overage)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("near_limit", &self.near_limit)?;
        out.put("path", &self.path)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "reset_at", &self.reset_at)?;
        crate::models::codec::put_some(out, "used", &self.used)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementLevelState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementLevelState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
