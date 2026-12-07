// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`WebhooksDeliveries::resend`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksDeliveriesResendOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl WebhooksDeliveriesResendOptions {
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

/// The webhooks deliveries API, from
/// [`Webhooks::deliveries`](crate::api::Webhooks::deliveries).
#[derive(Clone)]
pub struct WebhooksDeliveries {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for WebhooksDeliveries {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhooksDeliveries")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl WebhooksDeliveries {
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

    /// Get a webhook delivery
    ///
    /// One event queued for one endpoint, as its endpoint's deliveries list it: where it is in its
    /// retry cycle and the last answer.
    ///
    /// `GET /api/v2/webhooks/deliveries/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::WebhookDelivery> {
        crate::request::Request::new(http::Method::GET, "/api/v2/webhooks/deliveries/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Resend a webhook delivery
    ///
    /// Sends the event to the same endpoint again, now, as the same delivery (then `manual`).
    /// Attempt numbers continue from the last; an ended delivery gets a fresh retry budget. Refused
    /// while the endpoint is disabled or the delivery is being sent.
    ///
    /// `POST /api/v2/webhooks/deliveries/{id}/resend`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn resend(
        &self,
        id: &str,
        options: impl Into<Option<WebhooksDeliveriesResendOptions>>,
    ) -> crate::api::Call<crate::models::WebhookDelivery> {
        let WebhooksDeliveriesResendOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/webhooks/deliveries/{id}/resend",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
