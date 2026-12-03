// this file is @generated
use super::webhook_header_input::WebhookHeaderInput;

#[derive(Clone, Debug, PartialEq)]
pub struct CreateWebhookEndpointRequest {
    pub description: Option<Option<String>>,

    /// Event types to subscribe to. Omit or leave empty to receive every event type of the endpoint's API version (API v1's on v1 payloads, every type on
    /// API v2's) except Beta ones, which are sent only to endpoints that list them.
    pub event_types: Option<Vec<String>>,

    /// Custom headers sent with every delivery.
    pub headers: Option<Vec<WebhookHeaderInput>>,

    /// Deliveries started per second, at most (1 to 1000).
    pub rate_limit_per_sec: Option<Option<i32>>,

    /// HTTPS destination. Private and loopback addresses are rejected unless the
    /// instance is configured to allow them.
    pub url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateWebhookEndpointRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            description: None,
            event_types: None,
            headers: None,
            rate_limit_per_sec: None,
            url: url.into(),
            extra: serde_json::Map::new(),
        }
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

    /// Sets `event_types`.
    #[must_use]
    pub fn event_types(mut self, event_types: impl Into<Vec<String>>) -> Self {
        self.event_types = Some(event_types.into());
        self
    }

    /// Sets `headers`.
    #[must_use]
    pub fn headers(mut self, headers: impl Into<Vec<WebhookHeaderInput>>) -> Self {
        self.headers = Some(headers.into());
        self
    }

    /// Sets `rate_limit_per_sec`.
    #[must_use]
    pub fn rate_limit_per_sec(mut self, rate_limit_per_sec: impl Into<i32>) -> Self {
        self.rate_limit_per_sec = Some(Some(rate_limit_per_sec.into()));
        self
    }

    /// Sends `rate_limit_per_sec` as `null`, clearing it.
    #[must_use]
    pub fn clear_rate_limit_per_sec(mut self) -> Self {
        self.rate_limit_per_sec = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateWebhookEndpointRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.optional("event_types")?;
        let field_2 = fields.optional("headers")?;
        let field_3 = fields.nullable("rate_limit_per_sec")?;
        let field_4 = fields.required("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            event_types: field_1,
            headers: field_2,
            rate_limit_per_sec: field_3,
            url: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateWebhookEndpointRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "event_types", &self.event_types)?;
        crate::models::codec::put_some(out, "headers", &self.headers)?;
        crate::models::codec::put_some(out, "rate_limit_per_sec", &self.rate_limit_per_sec)?;
        out.put("url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateWebhookEndpointRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateWebhookEndpointRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
