// this file is @generated
use super::{
    entitlement_value::EntitlementValue, feature_kind::FeatureKind, feature_ref::FeatureRef,
    level_kind::LevelKind, level_resource::LevelResource, origin::Origin, own_grant::OwnGrant,
    policy::Policy, product_ref::ProductRef, resource_type_ref::ResourceTypeRef,
    subscription_ref::SubscriptionRef, usage_window::UsageWindow,
};

/// A feature the subscription includes, at the level it includes it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionEntitlement {
    /// The resource type the feature applies per; none: the customer.
    pub applies_per: Option<ResourceTypeRef>,

    pub deciding_subscription: Option<SubscriptionRef>,

    pub feature: FeatureRef,

    pub level: LevelKind,

    /// The feature's name.
    pub name: String,

    pub origin: Option<Origin>,

    pub own_grant: Option<OwnGrant>,

    pub policy: Option<Policy>,

    /// The product the feature belongs to; none for a feature of the whole catalog.
    pub product: Option<ProductRef>,

    /// A limit counted from credits that is `on`: the credit in its unit the deciding
    /// subscription can spend, never below 0.
    pub remaining: Option<rust_decimal::Decimal>,

    /// With `level: resource_type`: the resource the subscription is for.
    pub resource: Option<LevelResource>,

    /// With `level: resource_type`.
    pub resource_type: Option<ResourceTypeRef>,

    pub r#type: FeatureKind,

    /// What a number or a limit counts.
    pub unit: Option<String>,

    /// A limit's usage at the level: the count your app reported, or the metric's events over
    /// `window`; absent when it could not be read.
    pub used: Option<rust_decimal::Decimal>,

    /// The deciding subscription's value at the level.
    pub value: Option<EntitlementValue>,

    pub window: Option<UsageWindow>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionEntitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        feature: FeatureRef,
        level: impl Into<LevelKind>,
        name: impl Into<String>,
        r#type: impl Into<FeatureKind>,
    ) -> Self {
        Self {
            applies_per: None,
            deciding_subscription: None,
            feature,
            level: level.into(),
            name: name.into(),
            origin: None,
            own_grant: None,
            policy: None,
            product: None,
            remaining: None,
            resource: None,
            resource_type: None,
            r#type: r#type.into(),
            unit: None,
            used: None,
            value: None,
            window: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionEntitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("applies_per")?;
        let field_1 = fields.optional("deciding_subscription")?;
        let field_2 = fields.required("feature")?;
        let field_3 = fields.required("level")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.optional("origin")?;
        let field_6 = fields.optional("own_grant")?;
        let field_7 = fields.optional("policy")?;
        let field_8 = fields.optional("product")?;
        let field_9 = fields.optional("remaining")?;
        let field_10 = fields.optional("resource")?;
        let field_11 = fields.optional("resource_type")?;
        let field_12 = fields.required("type")?;
        let field_13 = fields.optional("unit")?;
        let field_14 = fields.optional("used")?;
        let field_15 = fields.optional("value")?;
        let field_16 = fields.optional("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            applies_per: field_0,
            deciding_subscription: field_1,
            feature: field_2,
            level: field_3,
            name: field_4,
            origin: field_5,
            own_grant: field_6,
            policy: field_7,
            product: field_8,
            remaining: field_9,
            resource: field_10,
            resource_type: field_11,
            r#type: field_12,
            unit: field_13,
            used: field_14,
            value: field_15,
            window: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionEntitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applies_per", &self.applies_per)?;
        crate::models::codec::put_some(out, "deciding_subscription", &self.deciding_subscription)?;
        out.put("feature", &self.feature)?;
        out.put("level", &self.level)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "origin", &self.origin)?;
        crate::models::codec::put_some(out, "own_grant", &self.own_grant)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "resource_type", &self.resource_type)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::put_some(out, "used", &self.used)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::put_some(out, "window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionEntitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionEntitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
