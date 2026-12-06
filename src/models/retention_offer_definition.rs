// this file is @generated
use super::{
    coupon_ref::CouponRef, offer_ref::OfferRef, plan_ref::PlanRef,
    retention_offer_id::RetentionOfferId, retention_offer_kind::RetentionOfferKind,
};

/// An offer the cancel flow makes for the reasons naming it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionOfferDefinition {
    pub archived: bool,

    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// A `coupon` offer's coupon.
    pub coupon: Option<CouponRef>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: String,

    pub id: RetentionOfferId,

    /// Fixed once created.
    pub kind: RetentionOfferKind,

    /// A `catalog_offer` offer's offer, or the offer a `coupon` offer's coupon gives.
    pub offer: Option<OfferRef>,

    /// A `plan_change` offer's plan, with the option it moves to; no option: the subscription's
    /// own when sold in its currency, else the one billing on the same period, else the first.
    pub plan: Option<PlanRef>,

    /// What the customer reads first.
    pub title: String,

    /// Its coupon or offer is archived, or its plan no longer sells its option: the flow skips
    /// it.
    pub unavailable: bool,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionOfferDefinition {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        description: impl Into<String>,
        id: impl Into<RetentionOfferId>,
        kind: impl Into<RetentionOfferKind>,
        title: impl Into<String>,
        unavailable: bool,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            archived,
            archived_at: None,
            coupon: None,
            created_at,
            description: description.into(),
            id: id.into(),
            kind: kind.into(),
            offer: None,
            plan: None,
            title: title.into(),
            unavailable,
            updated_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionOfferDefinition {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.optional("archived_at")?;
        let field_2 = fields.optional("coupon")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.required("description")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.required("kind")?;
        let field_7 = fields.optional("offer")?;
        let field_8 = fields.optional("plan")?;
        let field_9 = fields.required("title")?;
        let field_10 = fields.required("unavailable")?;
        let field_11 = fields.required("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            archived_at: field_1,
            coupon: field_2,
            created_at: field_3,
            description: field_4,
            id: field_5,
            kind: field_6,
            offer: field_7,
            plan: field_8,
            title: field_9,
            unavailable: field_10,
            updated_at: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionOfferDefinition {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("archived_at", &self.archived_at)?;
        out.put("coupon", &self.coupon)?;
        out.put("created_at", &self.created_at)?;
        out.put("description", &self.description)?;
        out.put("id", &self.id)?;
        out.put("kind", &self.kind)?;
        out.put("offer", &self.offer)?;
        out.put("plan", &self.plan)?;
        out.put("title", &self.title)?;
        out.put("unavailable", &self.unavailable)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionOfferDefinition {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionOfferDefinition {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
