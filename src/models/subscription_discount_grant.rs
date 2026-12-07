// this file is @generated
use super::{
    add_on_ref::AddOnRef, applied_coupon_id::AppliedCouponId, discount_value::DiscountValue,
    grant_dates::GrantDates, offer_grant_id::OfferGrantId, offer_grant_source::OfferGrantSource,
    offer_grant_window::OfferGrantWindow, subscription_grant_status::SubscriptionGrantStatus,
};

/// A discount grant on the subscription, billed through its coupon redemption.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionDiscountGrant {
    /// Only these add-ons' lines; the whole invoice when empty.
    pub add_ons: Vec<AddOnRef>,

    pub applied_at: chrono::DateTime<chrono::Utc>,

    /// The coupon redemption it bills through.
    pub applied_coupon: AppliedCouponId,

    pub dates: GrantDates,

    pub discount: DiscountValue,

    /// The offer's grant.
    pub id: OfferGrantId,

    pub source: OfferGrantSource,

    pub status: SubscriptionGrantStatus,

    /// `discount`: names this variant of `SubscriptionGrant`.
    pub r#type: String,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionDiscountGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<AddOnRef>,
        applied_at: chrono::DateTime<chrono::Utc>,
        applied_coupon: impl Into<AppliedCouponId>,
        dates: GrantDates,
        discount: impl Into<DiscountValue>,
        id: impl Into<OfferGrantId>,
        source: OfferGrantSource,
        status: impl Into<SubscriptionGrantStatus>,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            add_ons,
            applied_at,
            applied_coupon: applied_coupon.into(),
            dates,
            discount: discount.into(),
            id: id.into(),
            source,
            status: status.into(),
            r#type: "discount".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionDiscountGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.required("applied_at")?;
        let field_2 = fields.required("applied_coupon")?;
        let field_3 = fields.required("dates")?;
        let field_4 = fields.required("discount")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.required("source")?;
        let field_7 = fields.required("status")?;
        let field_8 = fields.required("type")?;
        let field_9 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            applied_at: field_1,
            applied_coupon: field_2,
            dates: field_3,
            discount: field_4,
            id: field_5,
            source: field_6,
            status: field_7,
            r#type: field_8,
            window: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionDiscountGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        out.put("applied_at", &self.applied_at)?;
        out.put("applied_coupon", &self.applied_coupon)?;
        out.put("dates", &self.dates)?;
        out.put("discount", &self.discount)?;
        out.put("id", &self.id)?;
        out.put("source", &self.source)?;
        out.put("status", &self.status)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionDiscountGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionDiscountGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
