// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsLevels::update`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsLevelsUpdateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsLevelsUpdateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The subscriptions levels API, from
/// [`Subscriptions::levels`](crate::api::Subscriptions::levels).
#[derive(Clone)]
pub struct SubscriptionsLevels {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsLevels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsLevels")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsLevels {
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

    /// Change a level
    ///
    /// Moves a usage-levels charge, named by its product, to another of its levels (`included`): a
    /// higher level applies at once, prorated; a lower one at the period's end. An `Idempotency-Key`
    /// is required.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/levels/{product}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        product: &str,
        change_level: crate::models::ChangeLevel,
        options: SubscriptionsLevelsUpdateOptions,
    ) -> crate::api::Call<crate::models::ChangeResult> {
        let SubscriptionsLevelsUpdateOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/levels/{product}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("product", product)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(change_level)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview a level change
    ///
    /// What moving a usage-levels charge, named by its product, to another of its levels
    /// (`included`) would bill and leave, nothing written. Without `when` a higher level applies at
    /// once and a lower one at the period's end; a higher level at `period_end` or a lower one
    /// `immediate` is refused (`422 when_refused`). No `Idempotency-Key` is taken.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/levels/{product}/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn preview(
        &self,
        id_or_external_id: &str,
        product: &str,
        change_level: crate::models::ChangeLevel,
    ) -> crate::api::Call<crate::models::ChangePreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/levels/{product}/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("product", product)
        .with_body_param(change_level)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
