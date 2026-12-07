// this file is @generated
use super::{
    disabled_reason::DisabledReason, event_type::EventType, webhook_endpoint_id::WebhookEndpointId,
    webhook_header::WebhookHeader,
};

/// The endpoint created, with its signing secret: read it again with `GET …/secret`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreatedWebhookEndpoint {
    /// The API version its payloads are rendered at: the `Meteroid-Version` it was created at,
    /// or the one a patch set: v2's envelopes, whose `data` reads as the resource's v2 GET.
    /// Absent on an endpoint created through v1 (or the dashboard before it pinned versions),
    /// which keeps v1's payloads. A pinned endpoint never changes shape: only a patch moves it.
    pub api_version: Option<String>,

    /// Archived (`POST …/archive`): it receives nothing more, and is read only in that answer.
    pub archived: bool,

    /// When it was archived; absent on a live endpoint.
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Failures since the last success; 0 again on any 2xx.
    pub consecutive_failures: i32,

    /// When it was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// What the endpoint is for, as the tenant wrote it.
    pub description: Option<String>,

    /// A disabled endpoint receives nothing: its deliveries are cancelled.
    pub disabled: bool,

    /// Why it is disabled; absent while it is enabled.
    pub disabled_reason: Option<DisabledReason>,

    /// The event types it receives, as a payload's `type` names them (`invoice.paid`). Empty:
    /// every event type of its `api_version` but the beta ones, sent only to endpoints naming
    /// them; with no `api_version` (API v1's payloads), API v1's event types.
    pub event_types: Vec<EventType>,

    /// The headers sent with every delivery, beside the signature's.
    pub headers: Vec<WebhookHeader>,

    /// The endpoint's id, `whe_…`.
    pub id: WebhookEndpointId,

    /// When a delivery to it last failed.
    pub last_failure_at: Option<chrono::DateTime<chrono::Utc>>,

    /// When it last answered a delivery with a 2xx.
    pub last_success_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Deliveries in flight at once, at most; set from the tenant's environment.
    pub max_in_flight: i32,

    /// A sensitive header waits for its value: the endpoint cannot be enabled before.
    pub needs_setup: bool,

    /// Unreachable several times in a row: nothing is sent before then, then one delivery at a
    /// time until it answers.
    pub paused_until: Option<chrono::DateTime<chrono::Utc>>,

    /// Deliveries started per second, at most.
    pub rate_limit_per_sec: Option<i32>,

    /// When it last changed; absent if it never did.
    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The HTTPS URL deliveries are POSTed to.
    pub url: String,

    /// The signing secret, `whsec_` and the base64 of 24 random bytes, as `WebhookSecret`'s.
    pub secret: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreatedWebhookEndpoint {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        consecutive_failures: i32,
        created_at: chrono::DateTime<chrono::Utc>,
        disabled: bool,
        event_types: Vec<EventType>,
        headers: Vec<WebhookHeader>,
        id: impl Into<WebhookEndpointId>,
        max_in_flight: i32,
        needs_setup: bool,
        url: impl Into<String>,
        secret: impl Into<String>,
    ) -> Self {
        Self {
            api_version: None,
            archived,
            archived_at: None,
            consecutive_failures,
            created_at,
            description: None,
            disabled,
            disabled_reason: None,
            event_types,
            headers,
            id: id.into(),
            last_failure_at: None,
            last_success_at: None,
            max_in_flight,
            needs_setup,
            paused_until: None,
            rate_limit_per_sec: None,
            updated_at: None,
            url: url.into(),
            secret: secret.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreatedWebhookEndpoint {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("api_version")?;
        let field_1 = fields.required("archived")?;
        let field_2 = fields.optional("archived_at")?;
        let field_3 = fields.required("consecutive_failures")?;
        let field_4 = fields.required("created_at")?;
        let field_5 = fields.optional("description")?;
        let field_6 = fields.required("disabled")?;
        let field_7 = fields.optional("disabled_reason")?;
        let field_8 = fields.required("event_types")?;
        let field_9 = fields.required("headers")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.optional("last_failure_at")?;
        let field_12 = fields.optional("last_success_at")?;
        let field_13 = fields.required("max_in_flight")?;
        let field_14 = fields.required("needs_setup")?;
        let field_15 = fields.optional("paused_until")?;
        let field_16 = fields.optional("rate_limit_per_sec")?;
        let field_17 = fields.optional("updated_at")?;
        let field_18 = fields.required("url")?;
        let field_19 = fields.required("secret")?;
        let rest = fields.rest()?;
        Ok(Self {
            api_version: field_0,
            archived: field_1,
            archived_at: field_2,
            consecutive_failures: field_3,
            created_at: field_4,
            description: field_5,
            disabled: field_6,
            disabled_reason: field_7,
            event_types: field_8,
            headers: field_9,
            id: field_10,
            last_failure_at: field_11,
            last_success_at: field_12,
            max_in_flight: field_13,
            needs_setup: field_14,
            paused_until: field_15,
            rate_limit_per_sec: field_16,
            updated_at: field_17,
            url: field_18,
            secret: field_19,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreatedWebhookEndpoint {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "api_version", &self.api_version)?;
        out.put("archived", &self.archived)?;
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("consecutive_failures", &self.consecutive_failures)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("disabled", &self.disabled)?;
        crate::models::codec::put_some(out, "disabled_reason", &self.disabled_reason)?;
        out.put("event_types", &self.event_types)?;
        out.put("headers", &self.headers)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "last_failure_at", &self.last_failure_at)?;
        crate::models::codec::put_some(out, "last_success_at", &self.last_success_at)?;
        out.put("max_in_flight", &self.max_in_flight)?;
        out.put("needs_setup", &self.needs_setup)?;
        crate::models::codec::put_some(out, "paused_until", &self.paused_until)?;
        crate::models::codec::put_some(out, "rate_limit_per_sec", &self.rate_limit_per_sec)?;
        crate::models::codec::put_some(out, "updated_at", &self.updated_at)?;
        out.put("url", &self.url)?;
        out.put("secret", &self.secret)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreatedWebhookEndpoint {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreatedWebhookEndpoint {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
