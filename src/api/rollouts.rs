// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Rollouts::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RolloutsListOptions {
    /// Only those in one of these statuses: repeat the parameter for several.
    pub status: Option<Vec<RolloutStatus>>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl RolloutsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<RolloutStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<RolloutStatus>>) -> Self {
        self.status = status;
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

/// Query and header parameters of [`Rollouts::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RolloutsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl RolloutsCreateOptions {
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

/// Query and header parameters of [`Rollouts::cancel`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RolloutsCancelOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl RolloutsCancelOptions {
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

/// Query and header parameters of [`Rollouts::schedule`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RolloutsScheduleOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl RolloutsScheduleOptions {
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

/// Query and header parameters of [`Rollouts::list_subscriptions`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RolloutsListSubscriptionsOptions {
    /// Only those in one of these statuses: repeat the parameter for several.
    pub status: Option<Vec<RolloutSubscriptionStatus>>,
    /// The `segment` query parameter.
    pub segment: Option<RolloutSegment>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl RolloutsListSubscriptionsOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status: None,
            segment: None,
            limit: None,
            after: None,
        }
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<RolloutSubscriptionStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<RolloutSubscriptionStatus>>) -> Self {
        self.status = status;
        self
    }

    /// Sets the `segment` query parameter.
    #[must_use]
    pub fn segment(mut self, segment: impl Into<RolloutSegment>) -> Self {
        self.segment = Some(segment.into());
        self
    }

    /// Sets the `segment` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_segment(mut self, segment: Option<RolloutSegment>) -> Self {
        self.segment = segment;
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

/// The rollouts API, from the client's
/// [`rollouts`](crate::api::Meteroid::rollouts).
#[derive(Clone)]
pub struct Rollouts {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Rollouts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rollouts")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Rollouts {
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
        options: impl Into<Option<RolloutsListOptions>>,
    ) -> crate::api::Call<crate::models::RolloutList> {
        let RolloutsListOptions {
            status,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/rollouts")
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List rollouts
    ///
    /// Plan feature.
    ///
    /// The tenant's rollouts, newest first unless `order=asc`, paged by cursor.
    ///
    /// `GET /api/v2/rollouts`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Rollout`](crate::models::Rollout) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<RolloutsListOptions>>,
    ) -> crate::api::PageCall<crate::models::RolloutList, crate::models::Rollout> {
        static WALK: crate::api::pagination::Walk<RolloutsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: RolloutsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::ROLLOUTS_LIST,
            call,
        )
    }

    /// Create a rollout
    ///
    /// Plan feature.
    ///
    /// A draft, its dry run: each live subscription of the cohort is prepared in the background, its
    /// proposal read in `GET /rollouts/{id}/subscriptions`. Nothing is written on a subscription
    /// until the rollout is scheduled.
    ///
    /// `POST /api/v2/rollouts`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_rollout: crate::models::CreateRollout,
        options: impl Into<Option<RolloutsCreateOptions>>,
    ) -> crate::api::Call<crate::models::Rollout> {
        let RolloutsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/rollouts")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_rollout)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a rollout
    ///
    /// Plan feature.
    ///
    /// `GET /api/v2/rollouts/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::Rollout> {
        crate::request::Request::new(http::Method::GET, "/api/v2/rollouts/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Cancel a rollout
    ///
    /// Plan feature.
    ///
    /// A draft is dropped. A scheduled rollout withdraws every change not live yet, its subscriptions
    /// staying on their current prices; a customer already told is told it will not happen. Changes
    /// already live stay. A source plan the rollout archived is unarchived.
    ///
    /// `POST /api/v2/rollouts/{id}/cancel`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn cancel(
        &self,
        id: &str,
        cancel_rollout: crate::models::CancelRollout,
        options: impl Into<Option<RolloutsCancelOptions>>,
    ) -> crate::api::Call<crate::models::Rollout> {
        let RolloutsCancelOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/rollouts/{id}/cancel")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(cancel_rollout)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Schedule a rollout
    ///
    /// Plan feature.
    ///
    /// A draft whose subscriptions are all prepared is scheduled: each change is written on its
    /// subscription and each customer told on their notice date. A plan move retiring its source
    /// archives that plan. Sales-led subscriptions under owner review wait for their owner.
    ///
    /// `POST /api/v2/rollouts/{id}/schedule`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn schedule(
        &self,
        id: &str,
        schedule_rollout: crate::models::ScheduleRollout,
        options: impl Into<Option<RolloutsScheduleOptions>>,
    ) -> crate::api::Call<crate::models::Rollout> {
        let RolloutsScheduleOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/rollouts/{id}/schedule")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(schedule_rollout)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    fn list_subscriptions_request(
        &self,
        id: &str,
        options: impl Into<Option<RolloutsListSubscriptionsOptions>>,
    ) -> crate::api::Call<crate::models::RolloutSubscriptionList> {
        let RolloutsListSubscriptionsOptions {
            status,
            segment,
            limit,
            after,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/rollouts/{id}/subscriptions")
            .with_path_param("id", id)
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("segment", segment)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List a rollout's subscriptions
    ///
    /// Plan feature.
    ///
    /// Every live subscription of its cohort, kept or left out with why, by subscription id, paged
    /// by cursor: what each is proposed, or was written.
    ///
    /// `GET /api/v2/rollouts/{id}/subscriptions`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`RolloutSubscription`](crate::models::RolloutSubscription) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_subscriptions(
        &self,
        id: &str,
        options: impl Into<Option<RolloutsListSubscriptionsOptions>>,
    ) -> crate::api::PageCall<
        crate::models::RolloutSubscriptionList,
        crate::models::RolloutSubscription,
    > {
        static WALK: crate::api::pagination::Walk<RolloutsListSubscriptionsOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id = id.to_string();
        let this = self.clone();
        let call = move |options: RolloutsListSubscriptionsOptions| {
            this.list_subscriptions_request(&id, options)
        };
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::ROLLOUTS_LIST_SUBSCRIPTIONS,
            call,
        )
    }

    /// List a subscription's price changes
    ///
    /// Plan feature.
    ///
    /// The changes rollouts wrote on the subscription and still ahead of it, by date, as its customer
    /// is told them.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/price-changes`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn list_subscription_price_changes(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::PriceChangeList> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/price-changes",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
