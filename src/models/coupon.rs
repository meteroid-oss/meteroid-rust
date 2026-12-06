// this file is @generated
use super::{
    coupon_applies_to::CouponAppliesTo, coupon_discount::CouponDiscount,
    coupon_eligibility::CouponEligibility, coupon_id::CouponId, duration_model::DurationModel,
    offer_ref::OfferRef,
};

/// A code customers redeem: it gives its own discount or promotional credit, or a catalog offer,
/// fixed when it is created.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Coupon {
    /// The plans and add-ons it may be redeemed with.
    pub applies_to: CouponAppliesTo,

    /// Archived: no longer redeemable, its code free for a new coupon.
    pub archived: bool,

    /// What customers redeem: exactly, else ignoring the case of ASCII letters when one live
    /// coupon matches so. A promotional credit code is stored upper-case.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    /// Not redeemable until enabled again; its redemptions keep what they were given.
    pub disabled: bool,

    /// What it takes off; null for a coupon giving an offer.
    pub discount: Option<CouponDiscount>,

    /// How long it discounts a subscription it is redeemed on; null for promotional credit and a
    /// coupon giving an offer (its grants have their windows).
    pub duration: Option<DurationModel>,

    /// Absent: anyone with the code.
    pub eligibility: Option<CouponEligibility>,

    /// Not redeemable from then on; its redemptions keep what they were given. Absent: it never
    /// expires.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: CouponId,

    /// Absent: never redeemed.
    pub last_redemption_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The catalog offer it gives; null for a coupon with a discount of its own.
    pub offer: Option<OfferRef>,

    /// How many times it was redeemed.
    pub redemption_count: i32,

    /// How many subscriptions may redeem it; none: no limit.
    pub redemption_limit: Option<i32>,

    /// One customer may redeem it more than once.
    pub reusable: bool,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Not redeemable before; none: from its creation.
    pub valid_from: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Coupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applies_to: CouponAppliesTo,
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        disabled: bool,
        id: impl Into<CouponId>,
        redemption_count: i32,
        reusable: bool,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            applies_to,
            archived,
            code: code.into(),
            created_at,
            description: None,
            disabled,
            discount: None,
            duration: None,
            eligibility: None,
            expires_at: None,
            id: id.into(),
            last_redemption_at: None,
            offer: None,
            redemption_count,
            redemption_limit: None,
            reusable,
            updated_at,
            valid_from: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Coupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applies_to")?;
        let field_1 = fields.required("archived")?;
        let field_2 = fields.required("code")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.optional("description")?;
        let field_5 = fields.required("disabled")?;
        let field_6 = fields.optional("discount")?;
        let field_7 = fields.optional("duration")?;
        let field_8 = fields.optional("eligibility")?;
        let field_9 = fields.optional("expires_at")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.optional("last_redemption_at")?;
        let field_12 = fields.optional("offer")?;
        let field_13 = fields.required("redemption_count")?;
        let field_14 = fields.optional("redemption_limit")?;
        let field_15 = fields.required("reusable")?;
        let field_16 = fields.required("updated_at")?;
        let field_17 = fields.optional("valid_from")?;
        let rest = fields.rest()?;
        Ok(Self {
            applies_to: field_0,
            archived: field_1,
            code: field_2,
            created_at: field_3,
            description: field_4,
            disabled: field_5,
            discount: field_6,
            duration: field_7,
            eligibility: field_8,
            expires_at: field_9,
            id: field_10,
            last_redemption_at: field_11,
            offer: field_12,
            redemption_count: field_13,
            redemption_limit: field_14,
            reusable: field_15,
            updated_at: field_16,
            valid_from: field_17,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Coupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applies_to", &self.applies_to)?;
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("disabled", &self.disabled)?;
        out.put("discount", &self.discount)?;
        out.put("duration", &self.duration)?;
        crate::models::codec::put_some(out, "eligibility", &self.eligibility)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "last_redemption_at", &self.last_redemption_at)?;
        out.put("offer", &self.offer)?;
        out.put("redemption_count", &self.redemption_count)?;
        crate::models::codec::put_some(out, "redemption_limit", &self.redemption_limit)?;
        out.put("reusable", &self.reusable)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Coupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Coupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
