// this file is @generated
use super::{
    coupon_ref::CouponRef, customer_ref::CustomerRef,
    offer_grant_source_type::OfferGrantSourceType, offer_ref::OfferRef, subscription::Subscription,
    subscription_grant::SubscriptionGrant,
};

/// An offer was applied to a subscription: its plan's start offer or a catalog offer at its
/// creation, one a coupon's code, the cancel flow or a signed quote gives, or one applied to the
/// running subscription. Sent once per application.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferAppliedEventData {
    pub applied_at: chrono::DateTime<chrono::Utc>,

    /// The coupon whose code gave it.
    pub coupon: Option<CouponRef>,

    pub customer: CustomerRef,

    /// The grants it gives, as the subscription's `grants` read them.
    pub grants: Vec<SubscriptionGrant>,

    /// The offer applied.
    pub offer: OfferRef,

    /// How it came to the subscription.
    pub source: OfferGrantSourceType,

    /// The subscription, as `GET /subscriptions/{id}` reads it.
    pub subscription: Subscription,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferAppliedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applied_at: chrono::DateTime<chrono::Utc>,
        customer: CustomerRef,
        grants: Vec<SubscriptionGrant>,
        offer: OfferRef,
        source: impl Into<OfferGrantSourceType>,
        subscription: Subscription,
    ) -> Self {
        Self {
            applied_at,
            coupon: None,
            customer,
            grants,
            offer,
            source: source.into(),
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferAppliedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applied_at")?;
        let field_1 = fields.optional("coupon")?;
        let field_2 = fields.required("customer")?;
        let field_3 = fields.required("grants")?;
        let field_4 = fields.required("offer")?;
        let field_5 = fields.required("source")?;
        let field_6 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied_at: field_0,
            coupon: field_1,
            customer: field_2,
            grants: field_3,
            offer: field_4,
            source: field_5,
            subscription: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferAppliedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applied_at", &self.applied_at)?;
        crate::models::codec::put_some(out, "coupon", &self.coupon)?;
        out.put("customer", &self.customer)?;
        out.put("grants", &self.grants)?;
        out.put("offer", &self.offer)?;
        out.put("source", &self.source)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferAppliedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferAppliedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
