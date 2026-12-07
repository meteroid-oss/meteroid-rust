// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CancellationFlowRetentionOffers::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowRetentionOffersListOptions {
    /// The archived too, after the live; false by default.
    pub include_archived: Option<bool>,
}

impl CancellationFlowRetentionOffersListOptions {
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

/// Query and header parameters of [`CancellationFlowRetentionOffers::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowRetentionOffersCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowRetentionOffersCreateOptions {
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

/// Query and header parameters of [`CancellationFlowRetentionOffers::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CancellationFlowRetentionOffersArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CancellationFlowRetentionOffersArchiveOptions {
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

/// The cancellation flow retention offers API, from
/// [`CancellationFlow::retention_offers`](crate::api::CancellationFlow::retention_offers).
#[derive(Clone)]
pub struct CancellationFlowRetentionOffers {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CancellationFlowRetentionOffers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CancellationFlowRetentionOffers")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CancellationFlowRetentionOffers {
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

    /// List retention offers
    ///
    /// Plan feature.
    ///
    /// The offers the cancel flow can make, newest first; the archived too with
    /// `include_archived=true`.
    ///
    /// `GET /api/v2/retention-offers`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<CancellationFlowRetentionOffersListOptions>>,
    ) -> crate::api::Call<crate::models::RetentionOfferList> {
        let CancellationFlowRetentionOffersListOptions { include_archived } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/retention-offers")
            .with_optional_query_param("include_archived", include_archived)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Create a retention offer
    ///
    /// Plan feature.
    ///
    /// An offer the cancel flow makes for the reasons naming it: a discount coupon, a plan change, an
    /// offer of the catalog, or a call from the team.
    ///
    /// `POST /api/v2/retention-offers`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_retention_offer: crate::models::CreateRetentionOffer,
        options: impl Into<Option<CancellationFlowRetentionOffersCreateOptions>>,
    ) -> crate::api::Call<crate::models::RetentionOfferDefinition> {
        let CancellationFlowRetentionOffersCreateOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/retention-offers")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_retention_offer)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a retention offer
    ///
    /// Plan feature.
    ///
    /// An offer of the cancel flow, archived or not.
    ///
    /// `GET /api/v2/retention-offers/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::RetentionOfferDefinition> {
        crate::request::Request::new(http::Method::GET, "/api/v2/retention-offers/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a retention offer
    ///
    /// Plan feature.
    ///
    /// A merge patch of a live offer; its kind is fixed. The reasons naming it make it as edited.
    ///
    /// `PATCH /api/v2/retention-offers/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn update(
        &self,
        id: &str,
        update_retention_offer: crate::models::UpdateRetentionOffer,
    ) -> crate::api::Call<crate::models::RetentionOfferDefinition> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/retention-offers/{id}")
            .with_path_param("id", id)
            .with_body_param(update_retention_offer)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a retention offer
    ///
    /// Plan feature.
    ///
    /// The flow makes it no more: the reasons naming it make none. Repeating it changes nothing.
    ///
    /// `POST /api/v2/retention-offers/{id}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id: &str,
        options: impl Into<Option<CancellationFlowRetentionOffersArchiveOptions>>,
    ) -> crate::api::Call<crate::models::RetentionOfferDefinition> {
        let CancellationFlowRetentionOffersArchiveOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/retention-offers/{id}/archive")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
