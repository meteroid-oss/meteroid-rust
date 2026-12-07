// this file is @generated
use super::{create_feature_request_item::CreateFeatureRequestItem, resource_name::ResourceName};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateFeatureRequest {
    /// The customer, by id or external id.
    pub customer: String,

    /// 1 to 20 things asked for, each once.
    pub items: Vec<CreateFeatureRequestItem>,

    pub message: Option<Option<String>>,

    /// Who asked (an email or a name).
    pub requested_by: Option<Option<String>>,

    /// One of the customer's stored resources the request is about.
    pub resource: Option<Option<ResourceName>>,

    /// One of the customer's subscriptions the request is about, by id or external id.
    pub subscription: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateFeatureRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: impl Into<String>, items: Vec<CreateFeatureRequestItem>) -> Self {
        Self {
            customer: customer.into(),
            items,
            message: None,
            requested_by: None,
            resource: None,
            subscription: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `message`.
    #[must_use]
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(Some(message.into()));
        self
    }

    /// Sends `message` as `null`, clearing it.
    #[must_use]
    pub fn clear_message(mut self) -> Self {
        self.message = Some(None);
        self
    }

    /// Sets `requested_by`.
    #[must_use]
    pub fn requested_by(mut self, requested_by: impl Into<String>) -> Self {
        self.requested_by = Some(Some(requested_by.into()));
        self
    }

    /// Sends `requested_by` as `null`, clearing it.
    #[must_use]
    pub fn clear_requested_by(mut self) -> Self {
        self.requested_by = Some(None);
        self
    }

    /// Sets `resource`.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<ResourceName>) -> Self {
        self.resource = Some(Some(resource.into()));
        self
    }

    /// Sends `resource` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource(mut self) -> Self {
        self.resource = Some(None);
        self
    }

    /// Sets `subscription`.
    #[must_use]
    pub fn subscription(mut self, subscription: impl Into<String>) -> Self {
        self.subscription = Some(Some(subscription.into()));
        self
    }

    /// Sends `subscription` as `null`, clearing it.
    #[must_use]
    pub fn clear_subscription(mut self) -> Self {
        self.subscription = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateFeatureRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("items")?;
        let field_2 = fields.nullable("message")?;
        let field_3 = fields.nullable("requested_by")?;
        let field_4 = fields.nullable("resource")?;
        let field_5 = fields.nullable("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            items: field_1,
            message: field_2,
            requested_by: field_3,
            resource: field_4,
            subscription: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateFeatureRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("items", &self.items)?;
        crate::models::codec::put_some(out, "message", &self.message)?;
        crate::models::codec::put_some(out, "requested_by", &self.requested_by)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateFeatureRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateFeatureRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
