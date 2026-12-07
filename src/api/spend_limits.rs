// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SpendLimits::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SpendLimitsListOptions {
    /// Archived limits too; false by default.
    pub include_archived: Option<bool>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl SpendLimitsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            include_archived: None,
            limit: None,
            after: None,
            order: None,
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

/// Query and header parameters of [`SpendLimits::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SpendLimitsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SpendLimitsCreateOptions {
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

/// Query and header parameters of [`SpendLimits::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SpendLimitsArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SpendLimitsArchiveOptions {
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

/// Query and header parameters of [`SpendLimits::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SpendLimitsUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SpendLimitsUnarchiveOptions {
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

/// The spend limits API, from the client's
/// [`spend_limits`](crate::api::Meteroid::spend_limits).
#[derive(Clone)]
pub struct SpendLimits {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SpendLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpendLimits")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SpendLimits {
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
        id_or_external_id: &str,
        options: impl Into<Option<SpendLimitsListOptions>>,
    ) -> crate::api::Call<crate::models::SpendLimitList> {
        let SpendLimitsListOptions {
            include_archived,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/spend-limits",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("include_archived", include_archived)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_optional_query_param("order", order)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's spend limits
    ///
    /// Plan feature.
    ///
    /// Newest first unless `order=asc`, with the usage charges of the customer's current billing
    /// periods. Archived ones are left out unless asked.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/spend-limits`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`SpendLimit`](crate::models::SpendLimit) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<SpendLimitsListOptions>>,
    ) -> crate::api::PageCall<crate::models::SpendLimitList, crate::models::SpendLimit> {
        static WALK: crate::api::pagination::Walk<SpendLimitsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call =
            move |options: SpendLimitsListOptions| this.list_request(&id_or_external_id, options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::SPEND_LIMITS_LIST,
            call,
        )
    }

    /// Create a spend limit
    ///
    /// Plan feature.
    ///
    /// Alerts on the customer's usage charges in one currency, at percentages of an amount, by
    /// webhook and, when `notify_customer`, by email to the customer.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/spend-limits`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        id_or_external_id: &str,
        create_spend_limit: crate::models::CreateSpendLimit,
        options: impl Into<Option<SpendLimitsCreateOptions>>,
    ) -> crate::api::Call<crate::models::SpendLimit> {
        let SpendLimitsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/spend-limits",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(create_spend_limit)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a spend limit
    ///
    /// Plan feature.
    ///
    /// As the customer's limits list it; an archived one too.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/spend-limits/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
        id: &str,
    ) -> crate::api::Call<crate::models::SpendLimit> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/spend-limits/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Update a spend limit
    ///
    /// Plan feature.
    ///
    /// A merge patch of its amount, thresholds, action or `notify_customer`. Send the `version` you
    /// read as `expected_version`: a limit changed since, for instance by the customer, is refused
    /// with 409.
    ///
    /// `PATCH /api/v2/customers/{id_or_external_id}/spend-limits/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        id: &str,
        update_spend_limit: crate::models::UpdateSpendLimit,
    ) -> crate::api::Call<crate::models::SpendLimit> {
        crate::request::Request::new(
            http::Method::PATCH,
            "/api/v2/customers/{id_or_external_id}/spend-limits/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_body_param(update_spend_limit)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Archive a spend limit
    ///
    /// Plan feature.
    ///
    /// It stops alerting; a reached one sends `spend_limit.cleared`. Archiving an archived limit
    /// answers it unchanged.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/spend-limits/{id}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_external_id: &str,
        id: &str,
        options: impl Into<Option<SpendLimitsArchiveOptions>>,
    ) -> crate::api::Call<crate::models::SpendLimit> {
        let SpendLimitsArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/spend-limits/{id}/archive",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Unarchive a spend limit
    ///
    /// Plan feature.
    ///
    /// It alerts again, from its current spend. Unarchiving a live limit answers it unchanged; a
    /// live limit in the same currency set by the same party refuses it (`409`).
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/spend-limits/{id}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_external_id: &str,
        id: &str,
        options: impl Into<Option<SpendLimitsUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::SpendLimit> {
        let SpendLimitsUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/spend-limits/{id}/unarchive",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
