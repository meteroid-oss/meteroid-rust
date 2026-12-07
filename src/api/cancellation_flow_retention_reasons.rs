// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CancellationFlowRetentionReasons::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowRetentionReasonsListOptions {
    /// The archived too, after the live; false by default.
    pub include_archived: Option<bool>,
}

impl CancellationFlowRetentionReasonsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            include_archived: None,
        }
    }

    /// Sets the `include_archived` query parameter.
    #[must_use]
    pub fn include_archived(mut self, include_archived: impl Into<bool>) -> Self {
        self.include_archived = Some(include_archived.into());
        self
    }

    /// Sets the `include_archived` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_include_archived(mut self, include_archived: Option<bool>) -> Self {
        self.include_archived = include_archived;
        self
    }
}

/// Query and header parameters of [`CancellationFlowRetentionReasons::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowRetentionReasonsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowRetentionReasonsCreateOptions {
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

/// Query and header parameters of [`CancellationFlowRetentionReasons::reorder`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowRetentionReasonsReorderOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowRetentionReasonsReorderOptions {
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

/// Query and header parameters of [`CancellationFlowRetentionReasons::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowRetentionReasonsArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowRetentionReasonsArchiveOptions {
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

/// The cancellation flow retention reasons API, from
/// [`CancellationFlow::retention_reasons`](crate::api::CancellationFlow::retention_reasons).
#[derive(Clone)]
pub struct CancellationFlowRetentionReasons {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CancellationFlowRetentionReasons {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancellationFlowRetentionReasons")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CancellationFlowRetentionReasons {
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

    /// List retention reasons
    ///
    /// Plan feature.
    ///
    /// The reasons the cancel flow asks, in its order; the archived too, after them, with
    /// `include_archived=true`.
    ///
    /// `GET /api/v2/retention-reasons`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<CancellationFlowRetentionReasonsListOptions>>,
    ) -> crate::api::Call<crate::models::RetentionReasonList> {
        let CancellationFlowRetentionReasonsListOptions { include_archived } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/retention-reasons")
            .with_optional_query_param("include_archived", include_archived)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Create a retention reason
    ///
    /// Plan feature.
    ///
    /// A reason the cancel flow asks, last in its order, with the offer it makes for it.
    ///
    /// `POST /api/v2/retention-reasons`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_retention_reason: crate::models::CreateRetentionReason,
        options: impl Into<Option<CancellationFlowRetentionReasonsCreateOptions>>,
    ) -> crate::api::Call<crate::models::RetentionReason> {
        let CancellationFlowRetentionReasonsCreateOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/retention-reasons")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_retention_reason)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Reorder retention reasons
    ///
    /// Plan feature.
    ///
    /// Sets the order the flow asks its live reasons in: every live reason, each once.
    ///
    /// `POST /api/v2/retention-reasons/reorder`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn reorder(
        &self,
        reorder_retention_reasons: crate::models::ReorderRetentionReasons,
        options: impl Into<Option<CancellationFlowRetentionReasonsReorderOptions>>,
    ) -> crate::api::Call<crate::models::RetentionReasonList> {
        let CancellationFlowRetentionReasonsReorderOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/retention-reasons/reorder")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(reorder_retention_reasons)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a retention reason
    ///
    /// Plan feature.
    ///
    /// A reason of the cancel flow, archived or not.
    ///
    /// `GET /api/v2/retention-reasons/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::RetentionReason> {
        crate::request::Request::new(http::Method::GET, "/api/v2/retention-reasons/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a retention reason
    ///
    /// Plan feature.
    ///
    /// A merge patch of a live reason: its label, or the offer made for it.
    ///
    /// `PATCH /api/v2/retention-reasons/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn update(
        &self,
        id: &str,
        update_retention_reason: crate::models::UpdateRetentionReason,
    ) -> crate::api::Call<crate::models::RetentionReason> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/retention-reasons/{id}")
            .with_path_param("id", id)
            .with_body_param(update_retention_reason)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a retention reason
    ///
    /// Plan feature.
    ///
    /// The flow asks it no more; the sessions that recorded it keep it. Repeating it changes nothing.
    ///
    /// `POST /api/v2/retention-reasons/{id}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id: &str,
        options: impl Into<Option<CancellationFlowRetentionReasonsArchiveOptions>>,
    ) -> crate::api::Call<crate::models::RetentionReason> {
        let CancellationFlowRetentionReasonsArchiveOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/retention-reasons/{id}/archive")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
