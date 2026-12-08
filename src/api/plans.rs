// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Plans::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PlansListOptions {
    /// Only the plans of this family, by code or id.
    pub family: Option<String>,
    /// Only the plans in one of these statuses (repeat the parameter for several); left out,
    /// every plan but the archived ones.
    pub status: Option<Vec<PlanStatus>>,
    /// The archived plans too; refused with `status`, which lists `archived` itself.
    pub include_archived: Option<bool>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl PlansListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            family: None,
            status: None,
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

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<PlanStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<PlanStatus>>) -> Self {
        self.status = status;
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

/// Query and header parameters of [`Plans::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PlansCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl PlansCreateOptions {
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

/// Query and header parameters of [`Plans::retrieve`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PlansRetrieveOptions {
    /// The `version` query parameter.
    pub version: Option<GetPlanVersion>,
}

impl PlansRetrieveOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self { version: None }
    }

    /// Sets the `version` query parameter.
    #[must_use]
    pub fn version(mut self, version: impl Into<GetPlanVersion>) -> Self {
        self.version = Some(version.into());
        self
    }

    /// Sets the `version` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_version(mut self, version: Option<GetPlanVersion>) -> Self {
        self.version = version;
        self
    }
}

/// Query and header parameters of [`Plans::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PlansArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl PlansArchiveOptions {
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

/// Query and header parameters of [`Plans::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PlansUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl PlansUnarchiveOptions {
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

/// Query and header parameters of [`Plans::list_versions`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PlansListVersionsOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first. Send the same one with each
    /// page's cursor.
    pub order: Option<Order>,
}

impl PlansListVersionsOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            limit: None,
            after: None,
            order: None,
        }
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

/// The plans API, from the client's
/// [`plans`](crate::api::Meteroid::plans).
#[derive(Clone)]
pub struct Plans {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Plans {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Plans")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Plans {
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

    /// The draft API, with the options of this one.
    #[must_use]
    pub fn draft(&self) -> super::PlansDraft {
        super::PlansDraft::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The entitlements API, with the options of this one.
    #[must_use]
    pub fn entitlements(&self) -> super::PlansEntitlements {
        super::PlansEntitlements::new(self.cfg.clone()).with_options(self.options.clone())
    }

    fn list_request(
        &self,
        options: impl Into<Option<PlansListOptions>>,
    ) -> crate::api::Call<crate::models::PlanList> {
        let PlansListOptions {
            family,
            status,
            include_archived,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/plans")
            .with_optional_query_param("family", family)
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("include_archived", include_archived)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List plans
    ///
    /// The tenant's plans newest first unless `order=asc`, paged by cursor, each without its versions
    /// (read one with `GET /plans/{id_or_code}`). Archived plans are left out unless `status=archived`.
    ///
    /// `GET /api/v2/plans`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Plan`](crate::models::Plan) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<PlansListOptions>>,
    ) -> crate::api::PageCall<crate::models::PlanList, crate::models::Plan> {
        static WALK: crate::api::pagination::Walk<PlansListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: PlansListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::PLANS_LIST,
            call,
        )
    }

    /// Create a plan
    ///
    /// The plan with its first version, a draft, in one transaction. Publish it with
    /// `POST /api/v2/plans/{id_or_code}/draft/publish`.
    ///
    /// `POST /api/v2/plans`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_plan: crate::models::CreatePlan,
        options: impl Into<Option<PlansCreateOptions>>,
    ) -> crate::api::Call<crate::models::Plan> {
        let PlansCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/plans")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_plan)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a plan
    ///
    /// The plan's live fields with one of its versions: the active one by default (the draft of a
    /// plan never published), `?version=draft`, or `?version=<number>`.
    ///
    /// `GET /api/v2/plans/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_code: &str,
        options: impl Into<Option<PlansRetrieveOptions>>,
    ) -> crate::api::Call<crate::models::Plan> {
        let PlansRetrieveOptions { version } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/plans/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_query_param("version", version)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a plan
    ///
    /// A JSON merge patch of its live fields: name, description, what it is sold for, listing and
    /// start offer, written together or not at all. Versions are written through the draft, the status by `…/archive` and `…/unarchive`.
    ///
    /// `PATCH /api/v2/plans/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_code: &str,
        update_plan: crate::models::UpdatePlan,
    ) -> crate::api::Call<crate::models::Plan> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/plans/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(update_plan)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a plan
    ///
    /// No longer sold, and off the self-serve ladder; its subscriptions keep it.
    ///
    /// `POST /api/v2/plans/{id_or_code}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<PlansArchiveOptions>>,
    ) -> crate::api::Call<crate::models::Plan> {
        let PlansArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/plans/{id_or_code}/archive")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Unarchive a plan
    ///
    /// Sold again; it does not return to the self-serve ladder by itself.
    ///
    /// `POST /api/v2/plans/{id_or_code}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<PlansUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::Plan> {
        let PlansUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/plans/{id_or_code}/unarchive")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    fn list_versions_request(
        &self,
        id_or_code: &str,
        options: impl Into<Option<PlansListVersionsOptions>>,
    ) -> crate::api::Call<crate::models::PlanVersionList> {
        let PlansListVersionsOptions {
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/plans/{id_or_code}/versions")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List a plan's versions
    ///
    /// Every version of the plan, newest first unless `order=asc`, paged by cursor: the published
    /// ones and the draft, each without its charges.
    ///
    /// `GET /api/v2/plans/{id_or_code}/versions`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`PlanVersionSummary`](crate::models::PlanVersionSummary) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_versions(
        &self,
        id_or_code: &str,
        options: impl Into<Option<PlansListVersionsOptions>>,
    ) -> crate::api::PageCall<crate::models::PlanVersionList, crate::models::PlanVersionSummary>
    {
        static WALK: crate::api::pagination::Walk<PlansListVersionsOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_code = id_or_code.to_string();
        let this = self.clone();
        let call = move |options: PlansListVersionsOptions| {
            this.list_versions_request(&id_or_code, options)
        };
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::PLANS_LIST_VERSIONS,
            call,
        )
    }
}
