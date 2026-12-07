// this file is @generated
use super::{event_type::EventType, webhook_header_input::WebhookHeaderInput};

/// A merge patch: a field left out is unchanged, `null` clears it; `event_types` and `headers`
/// replace the lists. Enabling an endpoint again resets its failure count.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateWebhookEndpoint {
    /// Pins its payloads to a published version (`2026-12-04`), from its next event on; it
    /// cannot be removed.
    pub api_version: Option<Option<String>>,

    /// `null` clears it.
    pub description: Option<Option<String>>,

    /// `true` disables it (`disabled_reason: manual`); `false` enables it again and resets its
    /// failure count.
    pub disabled: Option<Option<bool>>,

    /// Replaces the list; empty receives every event type of its `api_version` but the beta
    /// ones (API v1's event types with no `api_version`).
    pub event_types: Option<Option<Vec<EventType>>>,

    /// Replaces the list; a sensitive header sent without a value keeps the one it has.
    pub headers: Option<Option<Vec<WebhookHeaderInput>>>,

    /// 1 to 1000; `null` removes the limit.
    pub rate_limit_per_sec: Option<Option<i32>>,

    /// Another HTTPS URL, checked as on create.
    pub url: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateWebhookEndpoint {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            api_version: None,
            description: None,
            disabled: None,
            event_types: None,
            headers: None,
            rate_limit_per_sec: None,
            url: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `api_version`.
    #[must_use]
    pub fn api_version(mut self, api_version: impl Into<String>) -> Self {
        self.api_version = Some(Some(api_version.into()));
        self
    }

    /// Sends `api_version` as `null`, clearing it.
    #[must_use]
    pub fn clear_api_version(mut self) -> Self {
        self.api_version = Some(None);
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
    pub fn event_types(mut self, event_types: impl Into<Vec<EventType>>) -> Self {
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

impl crate::models::codec::Decode for UpdateWebhookEndpoint {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("api_version")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.nullable("disabled")?;
        let field_3 = fields.nullable("event_types")?;
        let field_4 = fields.nullable("headers")?;
        let field_5 = fields.nullable("rate_limit_per_sec")?;
        let field_6 = fields.nullable("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            api_version: field_0,
            description: field_1,
            disabled: field_2,
            event_types: field_3,
            headers: field_4,
            rate_limit_per_sec: field_5,
            url: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateWebhookEndpoint {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "api_version", &self.api_version)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "disabled", &self.disabled)?;
        crate::models::codec::put_some(out, "event_types", &self.event_types)?;
        crate::models::codec::put_some(out, "headers", &self.headers)?;
        crate::models::codec::put_some(out, "rate_limit_per_sec", &self.rate_limit_per_sec)?;
        crate::models::codec::put_some(out, "url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateWebhookEndpoint {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateWebhookEndpoint {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
