// this file is @generated
use super::{
    customer_ref::CustomerRef, price_change::PriceChange, rollout_review::RolloutReview,
    rollout_segment::RolloutSegment, rollout_segment_reason::RolloutSegmentReason,
    rollout_subscription_status::RolloutSubscriptionStatus, rollout_track::RolloutTrack,
    subscription_ref::SubscriptionRef,
};

/// One subscription of a rollout: where it stands and what it is, or was, written.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RolloutSubscription {
    pub applied_at: Option<chrono::DateTime<chrono::Utc>>,

    pub customer: CustomerRef,

    /// Why it is left out, blocked, changed or withdrawn.
    pub detail: Option<String>,

    /// The day its customer is told.
    pub notice_on: Option<chrono::NaiveDate>,

    pub notice_sent_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Whether its customer is sent the notice.
    pub notify: bool,

    /// What it is proposed, or was written; absent when left out or blocked.
    pub price_change: Option<PriceChange>,

    pub review: RolloutReview,

    pub segment: Option<RolloutSegment>,

    pub segment_reasons: Vec<RolloutSegmentReason>,

    pub status: RolloutSubscriptionStatus,

    pub subscription: SubscriptionRef,

    pub track: Option<RolloutTrack>,

    pub written_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RolloutSubscription {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        customer: CustomerRef,
        notify: bool,
        review: impl Into<RolloutReview>,
        segment_reasons: Vec<RolloutSegmentReason>,
        status: impl Into<RolloutSubscriptionStatus>,
        subscription: SubscriptionRef,
    ) -> Self {
        Self {
            applied_at: None,
            customer,
            detail: None,
            notice_on: None,
            notice_sent_at: None,
            notify,
            price_change: None,
            review: review.into(),
            segment: None,
            segment_reasons,
            status: status.into(),
            subscription,
            track: None,
            written_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RolloutSubscription {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("applied_at")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.optional("detail")?;
        let field_3 = fields.optional("notice_on")?;
        let field_4 = fields.optional("notice_sent_at")?;
        let field_5 = fields.required("notify")?;
        let field_6 = fields.optional("price_change")?;
        let field_7 = fields.required("review")?;
        let field_8 = fields.optional("segment")?;
        let field_9 = fields.required("segment_reasons")?;
        let field_10 = fields.required("status")?;
        let field_11 = fields.required("subscription")?;
        let field_12 = fields.optional("track")?;
        let field_13 = fields.optional("written_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied_at: field_0,
            customer: field_1,
            detail: field_2,
            notice_on: field_3,
            notice_sent_at: field_4,
            notify: field_5,
            price_change: field_6,
            review: field_7,
            segment: field_8,
            segment_reasons: field_9,
            status: field_10,
            subscription: field_11,
            track: field_12,
            written_at: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RolloutSubscription {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "applied_at", &self.applied_at)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "detail", &self.detail)?;
        crate::models::codec::put_some(out, "notice_on", &self.notice_on)?;
        crate::models::codec::put_some(out, "notice_sent_at", &self.notice_sent_at)?;
        out.put("notify", &self.notify)?;
        crate::models::codec::put_some(out, "price_change", &self.price_change)?;
        out.put("review", &self.review)?;
        crate::models::codec::put_some(out, "segment", &self.segment)?;
        out.put("segment_reasons", &self.segment_reasons)?;
        out.put("status", &self.status)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "track", &self.track)?;
        crate::models::codec::put_some(out, "written_at", &self.written_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RolloutSubscription {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RolloutSubscription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
