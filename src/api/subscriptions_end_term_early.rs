// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsEndTermEarly::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsEndTermEarlyCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SubscriptionsEndTermEarlyCreateOptions {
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

/// The subscriptions end term early API, from
/// [`Subscriptions::end_term_early`](crate::api::Subscriptions::end_term_early).
#[derive(Clone)]
pub struct SubscriptionsEndTermEarly {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsEndTermEarly {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsEndTermEarly")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsEndTermEarly {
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

    /// End a term early
    ///
    /// Plan feature.
    ///
    /// Cancels the subscription on a date its contract term does not let it end yet, giving the
    /// reason. A term with an early-termination fee bills it on the final invoice, unless
    /// `waive_charges`. Refused when the term lets the subscription end then (`422`): cancel it with
    /// `POST …/cancel`. An `Idempotency-Key` is required.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/end-term-early`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        id_or_external_id: &str,
        end_term_early_input: crate::models::EndTermEarlyInput,
        options: impl Into<Option<SubscriptionsEndTermEarlyCreateOptions>>,
    ) -> crate::api::Call<crate::models::ChangeResult> {
        let SubscriptionsEndTermEarlyCreateOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/end-term-early",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(end_term_early_input)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview ending a term early
    ///
    /// Plan feature.
    ///
    /// What `POST …/end-term-early` would issue, as `POST …/cancel/preview` reads a cancellation:
    /// the final invoice and credit note, and what ending the term early bills (`early_termination`).
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/end-term-early/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn preview(
        &self,
        id_or_external_id: &str,
        end_term_early_input: crate::models::EndTermEarlyInput,
    ) -> crate::api::Call<crate::models::ChangePreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/end-term-early/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(end_term_early_input)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
