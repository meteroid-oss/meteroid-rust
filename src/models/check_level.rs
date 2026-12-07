// this file is @generated
use super::{
    check_reason::CheckReason, entitlement_value::EntitlementValue, level_explain::LevelExplain,
    level_kind::LevelKind, level_resource::LevelResource, resource_type_ref::ResourceTypeRef,
    subscription_ref::SubscriptionRef,
};

/// A level, as checked: the customer as a whole, or the resource the check names.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CheckLevel {
    pub allowed: bool,

    /// The subscription whose value applies here, when several include the feature.
    pub deciding_subscription: Option<SubscriptionRef>,

    pub explain: Option<LevelExplain>,

    /// Past the limit of a level that allows usage past it and bills it.
    pub in_overage: bool,

    pub level: LevelKind,

    pub limit: Option<rust_decimal::Decimal>,

    pub near_limit: bool,

    /// The level the feature applies per (`applies_per`, else the customer): its value is the
    /// feature's. The other levels can only cap it.
    pub primary: bool,

    pub reason: Option<CheckReason>,

    /// A limit counted from credits: the credit in its unit the deciding subscription can spend
    /// (its own and credit of no subscription, restricted to no product or to the feature's),
    /// never below 0.
    pub remaining: Option<rust_decimal::Decimal>,

    pub reset_at: Option<chrono::DateTime<chrono::Utc>>,

    /// With `level: resource_type`: the resource this level is for.
    pub resource: Option<LevelResource>,

    /// With `level: resource_type`.
    pub resource_type: Option<ResourceTypeRef>,

    pub used: Option<rust_decimal::Decimal>,

    pub value: Option<EntitlementValue>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckLevel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        allowed: bool,
        in_overage: bool,
        level: impl Into<LevelKind>,
        near_limit: bool,
        primary: bool,
    ) -> Self {
        Self {
            allowed,
            deciding_subscription: None,
            explain: None,
            in_overage,
            level: level.into(),
            limit: None,
            near_limit,
            primary,
            reason: None,
            remaining: None,
            reset_at: None,
            resource: None,
            resource_type: None,
            used: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CheckLevel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("allowed")?;
        let field_1 = fields.optional("deciding_subscription")?;
        let field_2 = fields.optional("explain")?;
        let field_3 = fields.required("in_overage")?;
        let field_4 = fields.required("level")?;
        let field_5 = fields.optional("limit")?;
        let field_6 = fields.required("near_limit")?;
        let field_7 = fields.required("primary")?;
        let field_8 = fields.optional("reason")?;
        let field_9 = fields.optional("remaining")?;
        let field_10 = fields.optional("reset_at")?;
        let field_11 = fields.optional("resource")?;
        let field_12 = fields.optional("resource_type")?;
        let field_13 = fields.optional("used")?;
        let field_14 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            allowed: field_0,
            deciding_subscription: field_1,
            explain: field_2,
            in_overage: field_3,
            level: field_4,
            limit: field_5,
            near_limit: field_6,
            primary: field_7,
            reason: field_8,
            remaining: field_9,
            reset_at: field_10,
            resource: field_11,
            resource_type: field_12,
            used: field_13,
            value: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CheckLevel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("allowed", &self.allowed)?;
        crate::models::codec::put_some(out, "deciding_subscription", &self.deciding_subscription)?;
        crate::models::codec::put_some(out, "explain", &self.explain)?;
        out.put("in_overage", &self.in_overage)?;
        out.put("level", &self.level)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("near_limit", &self.near_limit)?;
        out.put("primary", &self.primary)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "reset_at", &self.reset_at)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "resource_type", &self.resource_type)?;
        crate::models::codec::put_some(out, "used", &self.used)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CheckLevel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CheckLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
