// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`PlansDraft::publish`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PlansDraftPublishOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl PlansDraftPublishOptions {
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

/// The plans draft API, from
/// [`Plans::draft`](crate::api::Plans::draft).
#[derive(Clone)]
pub struct PlansDraft {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for PlansDraft {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlansDraft")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl PlansDraft {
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

    /// Write the draft
    ///
    /// The whole draft: options, charges, terms and rows. Creates a draft with the next version
    /// number, or replaces the existing one, keeping its number. Rows left out, the billing day and
    /// what happens once credit runs out are carried over from the draft, else the active version.
    /// Sending the same body again is safe.
    ///
    /// `PUT /api/v2/plans/{id_or_code}/draft`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_code: &str,
        plan_draft: crate::models::PlanDraft,
    ) -> crate::api::Call<crate::models::Plan> {
        crate::request::Request::new(http::Method::PUT, "/api/v2/plans/{id_or_code}/draft")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(plan_draft)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Discard the draft
    ///
    /// The plan keeps its published versions; a plan never published goes with its draft.
    ///
    /// `DELETE /api/v2/plans/{id_or_code}/draft`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 429, 500, 503).
    pub fn delete(&self, id_or_code: &str) -> crate::api::Call<()> {
        crate::request::Request::new(http::Method::DELETE, "/api/v2/plans/{id_or_code}/draft")
            .with_path_param("id_or_code", id_or_code)
            .with_options(&self.options)
            .empty(&self.cfg)
    }

    /// Set the draft's phase template
    ///
    /// Plan feature.
    ///
    /// The phases a subscription to the version follows from its billing start, unless its creation
    /// states its own (`phases` on `POST /subscriptions`): replaced whole, `[]` removes them. Each
    /// phase starts `offset_months` after the billing start, a whole number of every period its
    /// charges bill on; it names the version's charges by product code or id (`plan_charge`), or
    /// those of the plan it or an earlier phase switches to. A seat floor the phase at offset 0 sets
    /// is restated by each later phase. Subscriptions already created keep their phases; the draft
    /// written again with `PUT …/draft` keeps the template. A plan sold in several currencies takes no
    /// amount (a price, a minimum, an add-on's price): set those on each subscription. Phases, and a
    /// phase minimum, are features of the organization's plan (`403`).
    ///
    /// `PUT /api/v2/plans/{id_or_code}/draft/phases`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update_phases(
        &self,
        id_or_code: &str,
        plan_phases_input: crate::models::PlanPhasesInput,
    ) -> crate::api::Call<crate::models::Plan> {
        crate::request::Request::new(http::Method::PUT, "/api/v2/plans/{id_or_code}/draft/phases")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(plan_phases_input)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Publish the draft
    ///
    /// Makes the draft the active version. A draft reading the same as the active version is
    /// discarded instead, and the active version returned: `200` either way.
    ///
    /// `POST /api/v2/plans/{id_or_code}/draft/publish`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn publish(
        &self,
        id_or_code: &str,
        options: impl Into<Option<PlansDraftPublishOptions>>,
    ) -> crate::api::Call<crate::models::Plan> {
        let PlansDraftPublishOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/plans/{id_or_code}/draft/publish",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Set the draft's default term
    ///
    /// Plan feature.
    ///
    /// The contract term a subscription to the version signs, unless its creation states its own
    /// (`term` on `POST /subscriptions`): its length and renewal a whole number of every period the
    /// version's charges bill on, its notice shorter than the term. The draft written again with
    /// `PUT …/draft` keeps it. Needs contract terms; a lock-in or an early-termination fee, full
    /// contract terms (`403`).
    ///
    /// `PUT /api/v2/plans/{id_or_code}/draft/term`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update_term(
        &self,
        id_or_code: &str,
        quote_term: crate::models::QuoteTerm,
    ) -> crate::api::Call<crate::models::Plan> {
        crate::request::Request::new(http::Method::PUT, "/api/v2/plans/{id_or_code}/draft/term")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(quote_term)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Remove the draft's default term
    ///
    /// Plan feature.
    ///
    /// Subscriptions to the version then run until cancelled, unless their creation states a term.
    ///
    /// `DELETE /api/v2/plans/{id_or_code}/draft/term`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 429, 500, 503).
    pub fn delete_term(&self, id_or_code: &str) -> crate::api::Call<crate::models::Plan> {
        crate::request::Request::new(
            http::Method::DELETE,
            "/api/v2/plans/{id_or_code}/draft/term",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
