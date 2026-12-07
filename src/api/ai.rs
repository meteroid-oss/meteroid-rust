// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Ai::ingest_litellm_logs`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct AiIngestLitellmLogsOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl AiIngestLitellmLogsOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            idempotency_key: None,
        }
    }

    /// Sets the `Idempotency-Key` header parameter.
    #[must_use]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    /// Sets the `Idempotency-Key` header parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_idempotency_key(mut self, idempotency_key: Option<String>) -> Self {
        self.idempotency_key = idempotency_key;
        self
    }
}

/// Query and header parameters of [`Ai::export_traces`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct AiExportTracesOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl AiExportTracesOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            idempotency_key: None,
        }
    }

    /// Sets the `Idempotency-Key` header parameter.
    #[must_use]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    /// Sets the `Idempotency-Key` header parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_idempotency_key(mut self, idempotency_key: Option<String>) -> Self {
        self.idempotency_key = idempotency_key;
        self
    }
}

/// The ai API, from the client's
/// [`ai`](crate::api::Meteroid::ai).
#[derive(Clone)]
pub struct Ai {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Ai {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ai")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Ai {
    pub(super) fn new(cfg: std::sync::Arc<Configuration>) -> Self {
        Self {
            cfg,
            options: crate::api::RequestOptions::default(),
        }
    }

    /// Applies `options` (headers, timeout, retries, idempotency key) to the calls made
    /// through the returned value.
    #[must_use]
    pub fn with_options(mut self, options: crate::api::RequestOptions) -> Self {
        self.options = options;
        self
    }

    /// Ingest LiteLLM logs
    ///
    /// Plan feature.
    ///
    /// For LiteLLM's generic API logger (`callbacks: ["generic_api"]`): a JSON array
    /// (`json_array`), one payload (`single`) or NDJSON. Each successful call becomes one
    /// `llm_tokens` event per token class, `event_id` `<litellm_call_id>:<class>`, so a resent batch
    /// bills once. `Meteroid-Customer-From` names where the customer's external id is (default
    /// `customer_org_alias,end_user,team_alias`; also `customer_member_id`, `team_id`, `user_id`,
    /// `key_alias`); `Meteroid-Event-Code` sets the event code. Payloads with no known customer are
    /// in `rejected`.
    ///
    /// `POST /api/v2/events/litellm`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 413, 422, 429, 500, 503).
    pub fn ingest_litellm_logs(
        &self,
        body: Vec<std::collections::HashMap<String, serde_json::Value>>,
        options: impl Into<Option<AiIngestLitellmLogsOptions>>,
    ) -> crate::api::Call<crate::models::LitellmIngestResult> {
        let AiIngestLitellmLogsOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/events/litellm")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(body)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Export OTLP traces
    ///
    /// Plan feature.
    ///
    /// Bills the LLM calls in an AI gateway's OTLP/HTTP trace export (endpoint
    /// `/api/v2/events/otlp`): protobuf or JSON, gzipped or not, answered in kind. Each span with
    /// `gen_ai.usage.*` token attributes becomes one `llm_tokens` event per token class, `event_id`
    /// `<request id>:<class>`, so a resent batch bills once. Other spans are ignored.
    ///
    /// - `Meteroid-Customer-From`: attributes holding the customer's external id (default
    ///   `meteroid.customer`, then LiteLLM's organization alias, end user and team alias).
    /// - `Meteroid-Request-Id-From`: default `litellm.call_id`, `gen_ai.request.id`, else
    ///   `<trace id>-`.
    /// - `Meteroid-Event-Code`: another event code.
    /// - `Meteroid-Input-Excludes-Cache`: providers (`gen_ai.provider.name`, `*` for all) whose
    ///   input tokens exclude the cache.
    ///
    /// Spans with no known customer are counted in `partialSuccess.rejectedSpans`.
    ///
    /// `POST /api/v2/events/otlp/v1/traces`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 413, 415, 422, 429, 500, 503).
    pub fn export_traces(
        &self,
        otlp_traces: crate::models::OtlpTraces,
        options: impl Into<Option<AiExportTracesOptions>>,
    ) -> crate::api::Call<crate::models::OtlpTracesResponse> {
        let AiExportTracesOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/events/otlp/v1/traces")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(otlp_traces)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
