// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsTimeline::retrieve`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsTimelineRetrieveOptions {
    /// How far the projection reads, 1 to 60 months; 12 by default.
    pub months: Option<i32>,
}

impl SubscriptionsTimelineRetrieveOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self { months: None }
    }

    /// Sets the `months` query parameter.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(months.into());
        self
    }

    /// Sets the `months` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_months(mut self, months: Option<i32>) -> Self {
        self.months = months;
        self
    }
}

/// Query and header parameters of [`SubscriptionsTimeline::edit`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsTimelineEditOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SubscriptionsTimelineEditOptions {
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

/// The subscriptions timeline API, from
/// [`Subscriptions::timeline`](crate::api::Subscriptions::timeline).
#[derive(Clone)]
pub struct SubscriptionsTimeline {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsTimeline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsTimeline")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsTimeline {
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

    /// Get a subscription's timeline
    ///
    /// Plan feature.
    ///
    /// Its phases, dated add-ons and discounts, its contract term, and the invoices its facts bill
    /// over the next months. A subscription created with phases (its own, its quote's or its plan's
    /// template) lists each of them in order, the one at offset 0 included: from the billing start
    /// (the trial's end when there is one), with its label and every charge price and seat floor it
    /// stated.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/timeline`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<SubscriptionsTimelineRetrieveOptions>>,
    ) -> crate::api::Call<crate::models::Timeline> {
        let SubscriptionsTimelineRetrieveOptions { months } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/timeline",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("months", months)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Edit a subscription's timeline
    ///
    /// Plan feature.
    ///
    /// Applies the edits in order in one transaction: all of them or none. Phases start on renewals
    /// (any day when prorated); a phase already started is never rewritten. An `Idempotency-Key` is
    /// required: an edit adding an add-on would add it twice on a retry. Once applied, an edit whose
    /// timeline cannot be read back answers `202`.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/timeline`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn edit(
        &self,
        id_or_external_id: &str,
        timeline_edit: crate::models::TimelineEdit,
        options: impl Into<Option<SubscriptionsTimelineEditOptions>>,
    ) -> crate::api::Call<crate::models::Timeline> {
        let SubscriptionsTimelineEditOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/timeline",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(timeline_edit)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview a timeline edit
    ///
    /// Plan feature.
    ///
    /// What the subscription would bill with the edit applied; nothing is written. Refused as the
    /// edit would be.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/timeline/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn preview(
        &self,
        id_or_external_id: &str,
        timeline_edit: crate::models::TimelineEdit,
    ) -> crate::api::Call<crate::models::TimelinePreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/timeline/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(timeline_edit)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
