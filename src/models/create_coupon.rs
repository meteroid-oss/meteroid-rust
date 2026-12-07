// this file is @generated
use super::{
    coupon_applies_to::CouponAppliesTo, coupon_discount::CouponDiscount,
    coupon_eligibility::CouponEligibility, duration_input::DurationInput,
};

/// A coupon to create: exactly one of `discount` and `offer`. Its code, what it gives, its
/// redemption limit and `reusable` never change after, but the offer a coupon gives.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCoupon {
    /// The plans and add-ons it may be redeemed with; anything when left out. A coupon giving
    /// an offer is scoped to plans only.
    pub applies_to: Option<CouponAppliesTo>,

    /// 1 to 64 ASCII letters, digits, `-` or `_`, unique among live coupons ignoring case.
    pub code: String,

    pub description: Option<Option<String>>,

    /// Its own discount or promotional credit.
    pub discount: Option<Option<CouponDiscount>>,

    /// With a discount: `forever` when left out, else `months`. Promotional credit and a coupon
    /// giving an offer take none.
    pub duration: Option<Option<DurationInput>>,

    /// Who may redeem it; anyone with the code when left out.
    pub eligibility: Option<Option<CouponEligibility>>,

    /// Not redeemable from then on.
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// The catalog offer it gives, by code or id: live, not archived.
    pub offer: Option<Option<String>>,

    /// How many subscriptions may redeem it, 1 at least; no limit when left out.
    pub redemption_limit: Option<Option<i32>>,

    /// Never on promotional credit, nor on a coupon giving an offer that gives credit.
    pub reusable: Option<bool>,

    /// Not redeemable before; before `expires_at` when both are sent.
    pub valid_from: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCoupon {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            applies_to: None,
            code: code.into(),
            description: None,
            discount: None,
            duration: None,
            eligibility: None,
            expires_at: None,
            offer: None,
            redemption_limit: None,
            reusable: None,
            valid_from: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `applies_to`.
    #[must_use]
    pub fn applies_to(mut self, applies_to: impl Into<CouponAppliesTo>) -> Self {
        self.applies_to = Some(applies_to.into());
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `discount`.
    #[must_use]
    pub fn discount(mut self, discount: impl Into<CouponDiscount>) -> Self {
        self.discount = Some(Some(discount.into()));
        self
    }

    /// Sends `discount` as `null`, clearing it.
    #[must_use]
    pub fn clear_discount(mut self) -> Self {
        self.discount = Some(None);
        self
    }

    /// Sets `duration`.
    #[must_use]
    pub fn duration(mut self, duration: impl Into<DurationInput>) -> Self {
        self.duration = Some(Some(duration.into()));
        self
    }

    /// Sends `duration` as `null`, clearing it.
    #[must_use]
    pub fn clear_duration(mut self) -> Self {
        self.duration = Some(None);
        self
    }

    /// Sets `eligibility`.
    #[must_use]
    pub fn eligibility(mut self, eligibility: impl Into<CouponEligibility>) -> Self {
        self.eligibility = Some(Some(eligibility.into()));
        self
    }

    /// Sends `eligibility` as `null`, clearing it.
    #[must_use]
    pub fn clear_eligibility(mut self) -> Self {
        self.eligibility = Some(None);
        self
    }

    /// Sets `expires_at`.
    #[must_use]
    pub fn expires_at(mut self, expires_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires_at = Some(Some(expires_at.into()));
        self
    }

    /// Sends `expires_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_expires_at(mut self) -> Self {
        self.expires_at = Some(None);
        self
    }

    /// Sets `offer`.
    #[must_use]
    pub fn offer(mut self, offer: impl Into<String>) -> Self {
        self.offer = Some(Some(offer.into()));
        self
    }

    /// Sends `offer` as `null`, clearing it.
    #[must_use]
    pub fn clear_offer(mut self) -> Self {
        self.offer = Some(None);
        self
    }

    /// Sets `redemption_limit`.
    #[must_use]
    pub fn redemption_limit(mut self, redemption_limit: impl Into<i32>) -> Self {
        self.redemption_limit = Some(Some(redemption_limit.into()));
        self
    }

    /// Sends `redemption_limit` as `null`, clearing it.
    #[must_use]
    pub fn clear_redemption_limit(mut self) -> Self {
        self.redemption_limit = Some(None);
        self
    }

    /// Sets `reusable`.
    #[must_use]
    pub fn reusable(mut self, reusable: impl Into<bool>) -> Self {
        self.reusable = Some(reusable.into());
        self
    }

    /// Sets `valid_from`.
    #[must_use]
    pub fn valid_from(mut self, valid_from: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.valid_from = Some(Some(valid_from.into()));
        self
    }

    /// Sends `valid_from` as `null`, clearing it.
    #[must_use]
    pub fn clear_valid_from(mut self) -> Self {
        self.valid_from = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateCoupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("applies_to")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.nullable("description")?;
        let field_3 = fields.nullable("discount")?;
        let field_4 = fields.nullable("duration")?;
        let field_5 = fields.nullable("eligibility")?;
        let field_6 = fields.nullable("expires_at")?;
        let field_7 = fields.nullable("offer")?;
        let field_8 = fields.nullable("redemption_limit")?;
        let field_9 = fields.optional("reusable")?;
        let field_10 = fields.nullable("valid_from")?;
        let rest = fields.rest()?;
        Ok(Self {
            applies_to: field_0,
            code: field_1,
            description: field_2,
            discount: field_3,
            duration: field_4,
            eligibility: field_5,
            expires_at: field_6,
            offer: field_7,
            redemption_limit: field_8,
            reusable: field_9,
            valid_from: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCoupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applies_to", &self.applies_to)?;
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "discount", &self.discount)?;
        crate::models::codec::put_some(out, "duration", &self.duration)?;
        crate::models::codec::put_some(out, "eligibility", &self.eligibility)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "redemption_limit", &self.redemption_limit)?;
        crate::models::codec::put_some(out, "reusable", &self.reusable)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCoupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCoupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
