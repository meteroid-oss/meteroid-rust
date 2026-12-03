// this file is @generated
use super::{customer_id::CustomerId, event_id::EventId, event_type::EventType};

/// Event-specific webhook schemas for type-safe webhook payloads
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerEvent {
    pub alias: Option<String>,

    pub billing_email: Option<String>,

    /// Absent until the customer's first subscription, invoice or wallet credit.
    pub currency: Option<String>,

    /// User-defined custom property values, keyed by definition key.
    pub custom_properties: serde_json::Value,

    pub customer_id: CustomerId,

    pub invoicing_emails: Vec<String>,

    pub name: String,

    pub phone: Option<String>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        custom_properties: serde_json::Value,
        customer_id: impl Into<CustomerId>,
        invoicing_emails: Vec<String>,
        name: impl Into<String>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            alias: None,
            billing_email: None,
            currency: None,
            custom_properties,
            customer_id: customer_id.into(),
            invoicing_emails,
            name: name.into(),
            phone: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("alias")?;
        let field_1 = fields.optional("billing_email")?;
        let field_2 = fields.optional("currency")?;
        let field_3 = fields.required("custom_properties")?;
        let field_4 = fields.required("customer_id")?;
        let field_5 = fields.required("invoicing_emails")?;
        let field_6 = fields.required("name")?;
        let field_7 = fields.optional("phone")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("timestamp")?;
        let field_10 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            alias: field_0,
            billing_email: field_1,
            currency: field_2,
            custom_properties: field_3,
            customer_id: field_4,
            invoicing_emails: field_5,
            name: field_6,
            phone: field_7,
            id: field_8,
            timestamp: field_9,
            r#type: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "alias", &self.alias)?;
        crate::models::codec::put_some(out, "billing_email", &self.billing_email)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("invoicing_emails", &self.invoicing_emails)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "phone", &self.phone)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
