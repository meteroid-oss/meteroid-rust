// this file is @generated
use super::{
    check_reason::CheckReason, entitlement_value::EntitlementValue, level_kind::LevelKind,
    level_resource::LevelResource, origin::Origin, policy::Policy,
    resource_type_ref::ResourceTypeRef, subscription_ref::SubscriptionRef,
    usage_window::UsageWindow,
};

/// A feature at one level: the customer as a whole, or the resource the request names.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementLevel {
    /// The subscription whose value applies here, when several include the feature.
    pub deciding_subscription: Option<SubscriptionRef>,

    pub level: LevelKind,

    pub origin: Option<Origin>,

    /// A limit's policy: the feature's, or the one a `set` row gives in its place.
    pub policy: Option<Policy>,

    /// The level the feature applies per (`applies_per`, else the customer): its value is the
    /// feature's, and none there means not entitled. The other levels can only cap it.
    pub primary: bool,

    /// `resource_required` or `not_subscribed`.
    pub reason: Option<CheckReason>,

    /// A limit counted from credits that is `on`: the credit in its unit the deciding
    /// subscription can spend, never below 0.
    pub remaining: Option<rust_decimal::Decimal>,

    /// With `level: resource_type`: the resource this level is for.
    pub resource: Option<LevelResource>,

    /// With `level: resource_type`.
    pub resource_type: Option<ResourceTypeRef>,

    /// A limit's usage: the count your app reported, or the metric's events for this level over
    /// `window`. Absent when it could not be read (warning `usage_unavailable`).
    pub used: Option<rust_decimal::Decimal>,

    /// Absent on the primary level: not entitled (`reason` tells when a resource is needed).
    /// Absent on another level: nothing caps the value there.
    pub value: Option<EntitlementValue>,

    pub window: Option<UsageWindow>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementLevel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(level: impl Into<LevelKind>, primary: bool) -> Self {
        Self {
            deciding_subscription: None,
            level: level.into(),
            origin: None,
            policy: None,
            primary,
            reason: None,
            remaining: None,
            resource: None,
            resource_type: None,
            used: None,
            value: None,
            window: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementLevel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("deciding_subscription")?;
        let field_1 = fields.required("level")?;
        let field_2 = fields.optional("origin")?;
        let field_3 = fields.optional("policy")?;
        let field_4 = fields.required("primary")?;
        let field_5 = fields.optional("reason")?;
        let field_6 = fields.optional("remaining")?;
        let field_7 = fields.optional("resource")?;
        let field_8 = fields.optional("resource_type")?;
        let field_9 = fields.optional("used")?;
        let field_10 = fields.optional("value")?;
        let field_11 = fields.optional("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            deciding_subscription: field_0,
            level: field_1,
            origin: field_2,
            policy: field_3,
            primary: field_4,
            reason: field_5,
            remaining: field_6,
            resource: field_7,
            resource_type: field_8,
            used: field_9,
            value: field_10,
            window: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementLevel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "deciding_subscription", &self.deciding_subscription)?;
        out.put("level", &self.level)?;
        crate::models::codec::put_some(out, "origin", &self.origin)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        out.put("primary", &self.primary)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "resource_type", &self.resource_type)?;
        crate::models::codec::put_some(out, "used", &self.used)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::put_some(out, "window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementLevel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
