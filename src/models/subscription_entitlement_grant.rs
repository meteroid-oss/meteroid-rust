// this file is @generated
use super::{
    entitlement_effect::EntitlementEffect, entitlement_id::EntitlementId,
    entitlement_value::EntitlementValue, feature_ref::FeatureRef, grant_dates::GrantDates,
    offer_grant_id::OfferGrantId, offer_grant_source::OfferGrantSource,
    offer_grant_window::OfferGrantWindow, subscription_grant_status::SubscriptionGrantStatus,
};

/// An entitlement grant on the subscription.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionEntitlementGrant {
    pub applied_at: chrono::DateTime<chrono::Utc>,

    pub dates: GrantDates,

    /// How the value combines with the plan's: a subscription's row replaces it (`set`).
    pub effect: EntitlementEffect,

    /// The entitlement row; null until the subscription starts.
    pub entitlement: Option<EntitlementId>,

    pub feature: FeatureRef,

    /// The offer's grant.
    pub id: OfferGrantId,

    pub source: OfferGrantSource,

    pub status: SubscriptionGrantStatus,

    /// `entitlement`: names this variant of `SubscriptionGrant`.
    pub r#type: String,

    pub value: EntitlementValue,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionEntitlementGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applied_at: chrono::DateTime<chrono::Utc>,
        dates: GrantDates,
        effect: impl Into<EntitlementEffect>,
        feature: FeatureRef,
        id: impl Into<OfferGrantId>,
        source: OfferGrantSource,
        status: impl Into<SubscriptionGrantStatus>,
        value: impl Into<EntitlementValue>,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            applied_at,
            dates,
            effect: effect.into(),
            entitlement: None,
            feature,
            id: id.into(),
            source,
            status: status.into(),
            r#type: "entitlement".into(),
            value: value.into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionEntitlementGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applied_at")?;
        let field_1 = fields.required("dates")?;
        let field_2 = fields.required("effect")?;
        let field_3 = fields.optional("entitlement")?;
        let field_4 = fields.required("feature")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.required("source")?;
        let field_7 = fields.required("status")?;
        let field_8 = fields.required("type")?;
        let field_9 = fields.required("value")?;
        let field_10 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied_at: field_0,
            dates: field_1,
            effect: field_2,
            entitlement: field_3,
            feature: field_4,
            id: field_5,
            source: field_6,
            status: field_7,
            r#type: field_8,
            value: field_9,
            window: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionEntitlementGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applied_at", &self.applied_at)?;
        out.put("dates", &self.dates)?;
        out.put("effect", &self.effect)?;
        out.put("entitlement", &self.entitlement)?;
        out.put("feature", &self.feature)?;
        out.put("id", &self.id)?;
        out.put("source", &self.source)?;
        out.put("status", &self.status)?;
        out.put("type", &self.r#type)?;
        out.put("value", &self.value)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionEntitlementGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionEntitlementGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
