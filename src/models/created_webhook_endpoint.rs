// this file is @generated
use super::{
    webhook_endpoint_disabled_reason::WebhookEndpointDisabledReason,
    webhook_endpoint_id::WebhookEndpointId, webhook_header::WebhookHeader,
};

/// The signing secret is returned in full here and never again outside the reveal
/// and rotate endpoints.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreatedWebhookEndpoint {
    /// Failures since the last success, reset to 0 on any 2xx.
    pub consecutive_failures: i32,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub disabled: bool,

    pub disabled_reason: Option<WebhookEndpointDisabledReason>,

    /// Subscribed event types. Empty means every event type of the endpoint's API version (API v1's on v1 payloads, every type on
    /// API v2's) except Beta ones, which are sent only to endpoints that list them.
    pub event_types: Vec<String>,

    /// Custom headers sent with every delivery.
    pub headers: Vec<WebhookHeader>,

    pub id: WebhookEndpointId,

    pub last_failure_at: Option<chrono::DateTime<chrono::Utc>>,

    pub last_success_at: Option<chrono::DateTime<chrono::Utc>>,

    /// How many deliveries this endpoint may have in flight at once. Read-only; it is
    /// set from the tenant's environment when the endpoint is created.
    pub max_in_flight: i32,

    /// A sensitive header still waits for its value; the endpoint cannot be enabled
    /// until it is set.
    pub needs_setup: bool,

    /// The endpoint was unreachable several times in a row: nothing is sent before
    /// this time, then it is retried one delivery at a time until it answers again.
    pub paused_until: Option<chrono::DateTime<chrono::Utc>>,

    /// Deliveries started per second, at most.
    pub rate_limit_per_sec: Option<i32>,

    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    pub url: String,

    pub secret: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreatedWebhookEndpoint {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        consecutive_failures: i32,
        created_at: chrono::DateTime<chrono::Utc>,
        disabled: bool,
        event_types: Vec<String>,
        headers: Vec<WebhookHeader>,
        id: impl Into<WebhookEndpointId>,
        max_in_flight: i32,
        needs_setup: bool,
        url: impl Into<String>,
        secret: impl Into<String>,
    ) -> Self {
        Self {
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
        let field_0 = fields.required("consecutive_failures")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.optional("description")?;
        let field_3 = fields.required("disabled")?;
        let field_4 = fields.optional("disabled_reason")?;
        let field_5 = fields.required("event_types")?;
        let field_6 = fields.required("headers")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.optional("last_failure_at")?;
        let field_9 = fields.optional("last_success_at")?;
        let field_10 = fields.required("max_in_flight")?;
        let field_11 = fields.required("needs_setup")?;
        let field_12 = fields.optional("paused_until")?;
        let field_13 = fields.optional("rate_limit_per_sec")?;
        let field_14 = fields.optional("updated_at")?;
        let field_15 = fields.required("url")?;
        let field_16 = fields.required("secret")?;
        let rest = fields.rest()?;
        Ok(Self {
            consecutive_failures: field_0,
            created_at: field_1,
            description: field_2,
            disabled: field_3,
            disabled_reason: field_4,
            event_types: field_5,
            headers: field_6,
            id: field_7,
            last_failure_at: field_8,
            last_success_at: field_9,
            max_in_flight: field_10,
            needs_setup: field_11,
            paused_until: field_12,
            rate_limit_per_sec: field_13,
            updated_at: field_14,
            url: field_15,
            secret: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreatedWebhookEndpoint {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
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
