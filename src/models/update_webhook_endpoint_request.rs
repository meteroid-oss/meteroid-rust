// this file is @generated
use super::webhook_header_input::WebhookHeaderInput;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateWebhookEndpointRequest {
    /// Omit to leave unchanged; send `null` or an empty string to clear.
    pub description: Option<Option<String>>,

    /// Re-enabling an endpoint also resets its consecutive failure count.
    pub disabled: Option<Option<bool>>,

    /// Replaces the subscription list. An empty array subscribes to every event type of the endpoint's API version (API v1's on v1 payloads, every type on
    /// API v2's) except Beta ones, which are sent only to endpoints that list them.
    pub event_types: Option<Option<Vec<String>>>,

    /// Replaces the custom header list. An empty array removes every header.
    pub headers: Option<Option<Vec<WebhookHeaderInput>>>,

    /// Omit to leave unchanged; send `null` to remove the rate limit.
    pub rate_limit_per_sec: Option<Option<i32>>,

    pub url: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateWebhookEndpointRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            disabled: None,
            event_types: None,
            headers: None,
            rate_limit_per_sec: None,
            url: None,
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

    /// Sets `disabled`.
    #[must_use]
    pub fn disabled(mut self, disabled: impl Into<bool>) -> Self {
        self.disabled = Some(Some(disabled.into()));
        self
    }

    /// Sends `disabled` as `null`, clearing it.
    #[must_use]
    pub fn clear_disabled(mut self) -> Self {
        self.disabled = Some(None);
        self
    }

    /// Sets `event_types`.
    #[must_use]
    pub fn event_types(mut self, event_types: impl Into<Vec<String>>) -> Self {
        self.event_types = Some(Some(event_types.into()));
        self
    }

    /// Sends `event_types` as `null`, clearing it.
    #[must_use]
    pub fn clear_event_types(mut self) -> Self {
        self.event_types = Some(None);
        self
    }

    /// Sets `headers`.
    #[must_use]
    pub fn headers(mut self, headers: impl Into<Vec<WebhookHeaderInput>>) -> Self {
        self.headers = Some(Some(headers.into()));
        self
    }

    /// Sends `headers` as `null`, clearing it.
    #[must_use]
    pub fn clear_headers(mut self) -> Self {
        self.headers = Some(None);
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

    /// Sets `url`.
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(Some(url.into()));
        self
    }

    /// Sends `url` as `null`, clearing it.
    #[must_use]
    pub fn clear_url(mut self) -> Self {
        self.url = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateWebhookEndpointRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("disabled")?;
        let field_2 = fields.nullable("event_types")?;
        let field_3 = fields.nullable("headers")?;
        let field_4 = fields.nullable("rate_limit_per_sec")?;
        let field_5 = fields.nullable("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            disabled: field_1,
            event_types: field_2,
            headers: field_3,
            rate_limit_per_sec: field_4,
            url: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateWebhookEndpointRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "disabled", &self.disabled)?;
        crate::models::codec::put_some(out, "event_types", &self.event_types)?;
        crate::models::codec::put_some(out, "headers", &self.headers)?;
        crate::models::codec::put_some(out, "rate_limit_per_sec", &self.rate_limit_per_sec)?;
        crate::models::codec::put_some(out, "url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateWebhookEndpointRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateWebhookEndpointRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
