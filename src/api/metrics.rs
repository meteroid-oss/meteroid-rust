// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Metrics::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct MetricsListOptions {
    /// Only the metrics of this family, by code or id.
    pub family: Option<String>,
    /// Archived metrics too.
    pub include_archived: Option<bool>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl MetricsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            family: None,
            include_archived: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `family` query parameter.
    #[must_use]
    pub fn family(mut self, family: impl Into<String>) -> Self {
        self.family = Some(family.into());
        self
    }

    /// Sets the `family` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_family(mut self, family: Option<String>) -> Self {
        self.family = family;
        self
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

    /// Sets the `limit` query parameter.
    #[must_use]
    pub fn limit(mut self, limit: impl Into<i32>) -> Self {
        self.limit = Some(limit.into());
        self
    }

    /// Sets the `limit` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_limit(mut self, limit: Option<i32>) -> Self {
        self.limit = limit;
        self
    }

    /// Sets the `after` query parameter.
    #[must_use]
    pub fn after(mut self, after: impl Into<String>) -> Self {
        self.after = Some(after.into());
        self
    }

    /// Sets the `after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_after(mut self, after: Option<String>) -> Self {
        self.after = after;
        self
    }

    /// Sets the `order` query parameter.
    #[must_use]
    pub fn order(mut self, order: impl Into<Order>) -> Self {
        self.order = Some(order.into());
        self
    }

    /// Sets the `order` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_order(mut self, order: Option<Order>) -> Self {
        self.order = order;
        self
    }
}

/// Query and header parameters of [`Metrics::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct MetricsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl MetricsCreateOptions {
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

/// Query and header parameters of [`Metrics::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct MetricsArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl MetricsArchiveOptions {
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

/// Query and header parameters of [`Metrics::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct MetricsUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl MetricsUnarchiveOptions {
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

/// The metrics API, from the client's
/// [`metrics`](crate::api::Meteroid::metrics).
#[derive(Clone)]
pub struct Metrics {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Metrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Metrics")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Metrics {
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

    fn list_request(
        &self,
        options: impl Into<Option<MetricsListOptions>>,
    ) -> crate::api::Call<crate::models::MetricList> {
        let MetricsListOptions {
            family,
            include_archived,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/metrics")
            .with_optional_query_param("family", family)
            .with_optional_query_param("include_archived", include_archived)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List metrics
    ///
    /// The tenant's metrics newest first unless `order=asc`, paged by cursor; archived ones only with
    /// `include_archived`.
    ///
    /// `GET /api/v2/metrics`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Metric`](crate::models::Metric) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<MetricsListOptions>>,
    ) -> crate::api::PageCall<crate::models::MetricList, crate::models::Metric> {
        static WALK: crate::api::pagination::Walk<MetricsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: MetricsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::METRICS_LIST,
            call,
        )
    }

    /// Create a metric
    ///
    /// Answers the metric created. Its `code`, `event_code`, `aggregation`, `group_by`, family and
    /// product never change after. A taken `code` is refused (`409 code_taken`), as is a
    /// `breakdown_by` the organization's plan does not include (`403`).
    ///
    /// `POST /api/v2/metrics`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_metric: crate::models::CreateMetric,
        options: impl Into<Option<MetricsCreateOptions>>,
    ) -> crate::api::Call<crate::models::Metric> {
        let MetricsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/metrics")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_metric)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a metric
    ///
    /// By id or code (its own, not its event code).
    ///
    /// `GET /api/v2/metrics/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id_or_code: &str) -> crate::api::Call<crate::models::Metric> {
        crate::request::Request::new(http::Method::GET, "/api/v2/metrics/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a metric
    ///
    /// A JSON merge patch. The code, event code, aggregation, group, family and product never change;
    /// the attribution changes the periods not yet finalized.
    ///
    /// `PATCH /api/v2/metrics/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_code: &str,
        update_metric: crate::models::UpdateMetric,
    ) -> crate::api::Call<crate::models::Metric> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/metrics/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(update_metric)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a metric
    ///
    /// Its code stays taken. Archiving an archived metric changes nothing.
    ///
    /// `POST /api/v2/metrics/{id_or_code}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<MetricsArchiveOptions>>,
    ) -> crate::api::Call<crate::models::Metric> {
        let MetricsArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/metrics/{id_or_code}/archive")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Preview a metric's attribution
    ///
    /// Where the last 7 days of its usage would go under `attributed_to`, sampled over 20 customers
    /// with subscriptions for a resource, and the draft invoices the change would recompute. Nothing
    /// is written.
    ///
    /// `POST /api/v2/metrics/{id_or_code}/attribution/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn preview_attribution(
        &self,
        id_or_code: &str,
        preview_attribution: crate::models::PreviewAttribution,
    ) -> crate::api::Call<crate::models::AttributionPreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/metrics/{id_or_code}/attribution/preview",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_body_param(preview_attribution)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Unarchive a metric
    ///
    /// Puts it back on the catalog for new uses. Unarchiving a live metric changes nothing.
    ///
    /// `POST /api/v2/metrics/{id_or_code}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<MetricsUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::Metric> {
        let MetricsUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/metrics/{id_or_code}/unarchive")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
