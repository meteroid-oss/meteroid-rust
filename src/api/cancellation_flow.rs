// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CancellationFlow::accept_offer`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowAcceptOfferOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowAcceptOfferOptions {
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

/// Query and header parameters of [`CancellationFlow::confirm`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowConfirmOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowConfirmOptions {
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

/// Query and header parameters of [`CancellationFlow::submit_reason`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowSubmitReasonOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowSubmitReasonOptions {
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

/// Query and header parameters of [`CancellationFlow::start`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowStartOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowStartOptions {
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

/// The cancellation flow API, from the client's
/// [`cancellation_flow`](crate::api::Meteroid::cancellation_flow).
#[derive(Clone)]
pub struct CancellationFlow {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CancellationFlow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancellationFlow")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CancellationFlow {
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

    /// The retention offers API, with the options of this one.
    #[must_use]
    pub fn retention_offers(&self) -> super::CancellationFlowRetentionOffers {
        super::CancellationFlowRetentionOffers::new(self.cfg.clone())
            .with_options(self.options.clone())
    }

    /// The retention reasons API, with the options of this one.
    #[must_use]
    pub fn retention_reasons(&self) -> super::CancellationFlowRetentionReasons {
        super::CancellationFlowRetentionReasons::new(self.cfg.clone())
            .with_options(self.options.clone())
    }

    /// Accept the retention offer
    ///
    /// Plan feature.
    ///
    /// Applies the offer presented for the session's reason and closes the session; the subscription
    /// stays.
    ///
    /// `POST /api/v2/cancellation-sessions/{id}/accept`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn accept_offer(
        &self,
        id: &str,
        options: impl Into<Option<CancellationFlowAcceptOfferOptions>>,
    ) -> crate::api::Call<crate::models::RetentionOfferAccepted> {
        let CancellationFlowAcceptOfferOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/cancellation-sessions/{id}/accept",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Confirm the cancellation
    ///
    /// Plan feature.
    ///
    /// Cancels the subscription at the end of its period and closes the session with the reason
    /// given.
    ///
    /// `POST /api/v2/cancellation-sessions/{id}/confirm`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn confirm(
        &self,
        id: &str,
        options: impl Into<Option<CancellationFlowConfirmOptions>>,
    ) -> crate::api::Call<crate::models::CancellationConfirmed> {
        let CancellationFlowConfirmOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/cancellation-sessions/{id}/confirm",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Submit a cancellation reason
    ///
    /// Plan feature.
    ///
    /// Records why the customer is leaving and returns the offer configured for that reason, when the
    /// customer may be given it.
    ///
    /// `POST /api/v2/cancellation-sessions/{id}/reason`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn submit_reason(
        &self,
        id: &str,
        cancellation_reason_input: crate::models::CancellationReasonInput,
        options: impl Into<Option<CancellationFlowSubmitReasonOptions>>,
    ) -> crate::api::Call<crate::models::CancellationReasonRecorded> {
        let CancellationFlowSubmitReasonOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/cancellation-sessions/{id}/reason",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(cancellation_reason_input)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get the cancel flow's settings
    ///
    /// Plan feature.
    ///
    /// Whether the flow runs, and how long a customer offered to stay waits for another offer.
    ///
    /// `GET /api/v2/retention-settings`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 429, 500, 503).
    pub fn retrieve_settings(&self) -> crate::api::Call<crate::models::RetentionSettings> {
        crate::request::Request::new(http::Method::GET, "/api/v2/retention-settings")
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update the cancel flow's settings
    ///
    /// Plan feature.
    ///
    /// A merge patch. Turning the flow on, or changing the cooldown while it may run, needs the flow
    /// in your plan; turning it off never does.
    ///
    /// `PATCH /api/v2/retention-settings`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn update_settings(
        &self,
        update_retention_settings: crate::models::UpdateRetentionSettings,
    ) -> crate::api::Call<crate::models::RetentionSettings> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/retention-settings")
            .with_body_param(update_retention_settings)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Start a cancellation flow
    ///
    /// Plan feature.
    ///
    /// Opens a cancellation session for the subscription and returns the reasons to ask for. When
    /// `enabled` is false, there is no flow to run: cancel the subscription directly.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/cancellation-flow`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn start(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CancellationFlowStartOptions>>,
    ) -> crate::api::Call<crate::models::CancellationSession> {
        let CancellationFlowStartOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/cancellation-flow",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
