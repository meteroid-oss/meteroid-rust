// this file is @generated
use super::{
    add_on_end::AddOnEnd, add_on_ref::AddOnRef, grant_dates::GrantDates,
    offer_grant_id::OfferGrantId, offer_grant_source::OfferGrantSource,
    offer_grant_window::OfferGrantWindow, subscription_add_on_id::SubscriptionAddOnId,
    subscription_grant_status::SubscriptionGrantStatus,
};

/// An add-on grant on the subscription.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionAddOnGrant {
    pub add_on: AddOnRef,

    pub applied_at: chrono::DateTime<chrono::Utc>,

    pub at_end: AddOnEnd,

    pub dates: GrantDates,

    /// The offer's grant.
    pub id: OfferGrantId,

    pub quantity: i32,

    pub source: OfferGrantSource,

    pub status: SubscriptionGrantStatus,

    /// The add-on given; null once withdrawn before it started.
    pub subscription_add_on: Option<SubscriptionAddOnId>,

    /// `add_on`: names this variant of `SubscriptionGrant`.
    pub r#type: String,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionAddOnGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_on: AddOnRef,
        applied_at: chrono::DateTime<chrono::Utc>,
        at_end: impl Into<AddOnEnd>,
        dates: GrantDates,
        id: impl Into<OfferGrantId>,
        quantity: i32,
        source: OfferGrantSource,
        status: impl Into<SubscriptionGrantStatus>,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            add_on,
            applied_at,
            at_end: at_end.into(),
            dates,
            id: id.into(),
            quantity,
            source,
            status: status.into(),
            subscription_add_on: None,
            r#type: "add_on".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionAddOnGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.required("applied_at")?;
        let field_2 = fields.required("at_end")?;
        let field_3 = fields.required("dates")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.required("quantity")?;
        let field_6 = fields.required("source")?;
        let field_7 = fields.required("status")?;
        let field_8 = fields.optional("subscription_add_on")?;
        let field_9 = fields.required("type")?;
        let field_10 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            applied_at: field_1,
            at_end: field_2,
            dates: field_3,
            id: field_4,
            quantity: field_5,
            source: field_6,
            status: field_7,
            subscription_add_on: field_8,
            r#type: field_9,
            window: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionAddOnGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        out.put("applied_at", &self.applied_at)?;
        out.put("at_end", &self.at_end)?;
        out.put("dates", &self.dates)?;
        out.put("id", &self.id)?;
        out.put("quantity", &self.quantity)?;
        out.put("source", &self.source)?;
        out.put("status", &self.status)?;
        out.put("subscription_add_on", &self.subscription_add_on)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionAddOnGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionAddOnGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
