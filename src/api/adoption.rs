// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Adoption::list_accounts`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct AdoptionListAccountsOptions {
    /// `in_progress`, `stalled` or `completed`, comma separated; every status when left out.
    pub status: Option<String>,
    /// Stall reasons, comma separated.
    pub reason: Option<String>,
    /// Customers created in the last N days; all time when left out.
    pub created_within_days: Option<i32>,
    /// `self_serve`, `sales`, `partner` or `unknown`, comma separated.
    pub motion: Option<String>,
    /// Sources recorded on the first touch, comma separated.
    pub source: Option<String>,
    /// Campaigns recorded on the first touch, comma separated.
    pub campaign: Option<String>,
    /// Plan ids of the current subscription, comma separated.
    pub plan: Option<String>,
    /// Owner user ids, comma separated.
    pub owner: Option<String>,
    /// Matches the name or the external id.
    pub search: Option<String>,
    /// `value` (money at stake first, the default), `days_stuck`, `created` or `name`. `created`
    /// and `name` keep their order between the hourly recomputations, for syncing.
    pub sort: Option<String>,
    /// 1 to 1000; 100 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl AdoptionListAccountsOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status: None,
            reason: None,
            created_within_days: None,
            motion: None,
            source: None,
            campaign: None,
            plan: None,
            owner: None,
            search: None,
            sort: None,
            limit: None,
            after: None,
        }
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<String>) -> Self {
        self.status = status;
        self
    }

    /// Sets the `reason` query parameter.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Sets the `reason` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_reason(mut self, reason: Option<String>) -> Self {
        self.reason = reason;
        self
    }

    /// Sets the `created_within_days` query parameter.
    #[must_use]
    pub fn created_within_days(mut self, created_within_days: impl Into<i32>) -> Self {
        self.created_within_days = Some(created_within_days.into());
        self
    }

    /// Sets the `created_within_days` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_created_within_days(mut self, created_within_days: Option<i32>) -> Self {
        self.created_within_days = created_within_days;
        self
    }

    /// Sets the `motion` query parameter.
    #[must_use]
    pub fn motion(mut self, motion: impl Into<String>) -> Self {
        self.motion = Some(motion.into());
        self
    }

    /// Sets the `motion` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_motion(mut self, motion: Option<String>) -> Self {
        self.motion = motion;
        self
    }

    /// Sets the `source` query parameter.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Sets the `source` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_source(mut self, source: Option<String>) -> Self {
        self.source = source;
        self
    }

    /// Sets the `campaign` query parameter.
    #[must_use]
    pub fn campaign(mut self, campaign: impl Into<String>) -> Self {
        self.campaign = Some(campaign.into());
        self
    }

    /// Sets the `campaign` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_campaign(mut self, campaign: Option<String>) -> Self {
        self.campaign = campaign;
        self
    }

    /// Sets the `plan` query parameter.
    #[must_use]
    pub fn plan(mut self, plan: impl Into<String>) -> Self {
        self.plan = Some(plan.into());
        self
    }

    /// Sets the `plan` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_plan(mut self, plan: Option<String>) -> Self {
        self.plan = plan;
        self
    }

    /// Sets the `owner` query parameter.
    #[must_use]
    pub fn owner(mut self, owner: impl Into<String>) -> Self {
        self.owner = Some(owner.into());
        self
    }

    /// Sets the `owner` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_owner(mut self, owner: Option<String>) -> Self {
        self.owner = owner;
        self
    }

    /// Sets the `search` query parameter.
    #[must_use]
    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }

    /// Sets the `search` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_search(mut self, search: Option<String>) -> Self {
        self.search = search;
        self
    }

    /// Sets the `sort` query parameter.
    #[must_use]
    pub fn sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = Some(sort.into());
        self
    }

    /// Sets the `sort` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_sort(mut self, sort: Option<String>) -> Self {
        self.sort = sort;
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
}

/// Query and header parameters of [`Adoption::report_milestone`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct AdoptionReportMilestoneOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl AdoptionReportMilestoneOptions {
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

/// The adoption API, from the client's
/// [`adoption`](crate::api::Meteroid::adoption).
#[derive(Clone)]
pub struct Adoption {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Adoption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Adoption")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Adoption {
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

    fn list_accounts_request(
        &self,
        options: impl Into<Option<AdoptionListAccountsOptions>>,
    ) -> crate::api::Call<crate::models::AdoptionAccountList> {
        let AdoptionListAccountsOptions {
            status,
            reason,
            created_within_days,
            motion,
            source,
            campaign,
            plan,
            owner,
            search,
            sort,
            limit,
            after,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/adoption/accounts")
            .with_optional_query_param("status", status)
            .with_optional_query_param("reason", reason)
            .with_optional_query_param("created_within_days", created_within_days)
            .with_optional_query_param("motion", motion)
            .with_optional_query_param("source", source)
            .with_optional_query_param("campaign", campaign)
            .with_optional_query_param("plan", plan)
            .with_optional_query_param("owner", owner)
            .with_optional_query_param("search", search)
            .with_optional_query_param("sort", sort)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List adoption accounts
    ///
    /// Plan feature.
    ///
    /// Customers on their way to their first payment, the money at stake first: the chase list.
    /// Recomputed hourly. Needs Analytics.
    ///
    /// `GET /api/v2/adoption/accounts`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`AdoptionAccount`](crate::models::AdoptionAccount) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list_accounts(
        &self,
        options: impl Into<Option<AdoptionListAccountsOptions>>,
    ) -> crate::api::PageCall<crate::models::AdoptionAccountList, crate::models::AdoptionAccount>
    {
        static WALK: crate::api::pagination::Walk<AdoptionListAccountsOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: AdoptionListAccountsOptions| this.list_accounts_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::ADOPTION_LIST_ACCOUNTS,
            call,
        )
    }

    /// Get a customer's adoption
    ///
    /// Plan feature.
    ///
    /// Its status on the way to its first payment, why it is stalled, and every milestone of your
    /// adoption definition with when it was reached. Recomputed hourly. Needs Analytics.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/adoption`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::CustomerAdoption> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/adoption",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Report a milestone
    ///
    /// Plan feature.
    ///
    /// Records the first time the customer reached one of your `reported` milestones. A repeat
    /// keeps the first stamp and answers `200` with it; a new stamp answers `201`.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/milestones`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn report_milestone(
        &self,
        id_or_external_id: &str,
        report_milestone: crate::models::ReportMilestone,
        options: impl Into<Option<AdoptionReportMilestoneOptions>>,
    ) -> crate::api::Call<crate::models::ReportedMilestone> {
        let AdoptionReportMilestoneOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/milestones",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(report_milestone)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Remove a reported milestone
    ///
    /// Plan feature.
    ///
    /// Deletes a stamp sent by mistake; the customer's state follows on the next hourly pass.
    /// Usage milestones are derived from events and cannot be removed this way.
    ///
    /// `DELETE /api/v2/customers/{id_or_external_id}/milestones/{code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn delete_milestone(&self, id_or_external_id: &str, code: &str) -> crate::api::Call<()> {
        crate::request::Request::new(
            http::Method::DELETE,
            "/api/v2/customers/{id_or_external_id}/milestones/{code}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("code", code)
        .with_options(&self.options)
        .empty(&self.cfg)
    }
}
