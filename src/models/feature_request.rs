// this file is @generated
use super::{
    customer_ref::CustomerRef, feature_request_item::FeatureRequestItem,
    feature_request_source::FeatureRequestSource, feature_request_status::FeatureRequestStatus,
    resource_ref::ResourceRef, subscription_ref::SubscriptionRef,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FeatureRequest {
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub customer: CustomerRef,

    /// What the customer was emailed on resolving it, if anything.
    pub customer_message: Option<String>,

    pub customer_notified_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: String,

    pub items: Vec<FeatureRequestItem>,

    pub message: String,

    /// Who asked, as the requester wrote it (an email or a name).
    pub requested_by: Option<String>,

    /// The operator's internal note on resolving it.
    pub resolution_note: Option<String>,

    pub resolved_at: Option<chrono::DateTime<chrono::Utc>>,

    pub resource: Option<ResourceRef>,

    pub source: FeatureRequestSource,

    pub status: FeatureRequestStatus,

    pub subscription: Option<SubscriptionRef>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FeatureRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        customer: CustomerRef,
        id: impl Into<String>,
        items: Vec<FeatureRequestItem>,
        message: impl Into<String>,
        source: impl Into<FeatureRequestSource>,
        status: impl Into<FeatureRequestStatus>,
    ) -> Self {
        Self {
            created_at,
            customer,
            customer_message: None,
            customer_notified_at: None,
            id: id.into(),
            items,
            message: message.into(),
            requested_by: None,
            resolution_note: None,
            resolved_at: None,
            resource: None,
            source: source.into(),
            status: status.into(),
            subscription: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for FeatureRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.optional("customer_message")?;
        let field_3 = fields.optional("customer_notified_at")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.required("items")?;
        let field_6 = fields.required("message")?;
        let field_7 = fields.optional("requested_by")?;
        let field_8 = fields.optional("resolution_note")?;
        let field_9 = fields.optional("resolved_at")?;
        let field_10 = fields.optional("resource")?;
        let field_11 = fields.required("source")?;
        let field_12 = fields.required("status")?;
        let field_13 = fields.optional("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            customer: field_1,
            customer_message: field_2,
            customer_notified_at: field_3,
            id: field_4,
            items: field_5,
            message: field_6,
            requested_by: field_7,
            resolution_note: field_8,
            resolved_at: field_9,
            resource: field_10,
            source: field_11,
            status: field_12,
            subscription: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FeatureRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "customer_message", &self.customer_message)?;
        crate::models::codec::put_some(out, "customer_notified_at", &self.customer_notified_at)?;
        out.put("id", &self.id)?;
        out.put("items", &self.items)?;
        out.put("message", &self.message)?;
        crate::models::codec::put_some(out, "requested_by", &self.requested_by)?;
        crate::models::codec::put_some(out, "resolution_note", &self.resolution_note)?;
        crate::models::codec::put_some(out, "resolved_at", &self.resolved_at)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        out.put("source", &self.source)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FeatureRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FeatureRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
