// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Subscriptions::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsListOptions {
    /// Only this customer's: its id or external id.
    pub customer: Option<String>,
    /// Only those on this plan, by code or id.
    pub plan: Option<String>,
    /// Only those in one of these statuses: repeat the parameter for several
    /// (`?status=active&status=trial_active`).
    pub status: Option<Vec<SubscriptionStatus>>,
    /// Only those changed after this moment (RFC 3339), to sync changes since a last read. A
    /// change can commit under a time earlier than one already read: ask from the latest
    /// `updated_at` read minus 5 minutes, and skip what reads again unchanged.
    pub updated_after: Option<chrono::DateTime<chrono::Utc>>,
    /// Only those created after this moment (RFC 3339).
    pub created_after: Option<chrono::DateTime<chrono::Utc>>,
    /// Only those created before this moment (RFC 3339).
    pub created_before: Option<chrono::DateTime<chrono::Utc>>,
    /// Only those whose trial is ending (running, ending within `trial_ends_within_days`),
    /// awaiting a decision or awaiting payment.
    pub trial: Option<TrialListParam>,
    /// With `trial=ending`: within this many days from today, 1 to 3650; 7 by default.
    pub trial_ends_within_days: Option<i32>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl SubscriptionsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
            plan: None,
            status: None,
            updated_after: None,
            created_after: None,
            created_before: None,
            trial: None,
            trial_ends_within_days: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `customer` query parameter.
    #[must_use]
    pub fn customer(mut self, customer: impl Into<String>) -> Self {
        self.customer = Some(customer.into());
        self
    }

    /// Sets the `customer` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_customer(mut self, customer: Option<String>) -> Self {
        self.customer = customer;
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

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<SubscriptionStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<SubscriptionStatus>>) -> Self {
        self.status = status;
        self
    }

    /// Sets the `updated_after` query parameter.
    #[must_use]
    pub fn updated_after(
        mut self,
        updated_after: impl Into<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.updated_after = Some(updated_after.into());
        self
    }

    /// Sets the `updated_after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_updated_after(
        mut self,
        updated_after: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.updated_after = updated_after;
        self
    }

    /// Sets the `created_after` query parameter.
    #[must_use]
    pub fn created_after(
        mut self,
        created_after: impl Into<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_after = Some(created_after.into());
        self
    }

    /// Sets the `created_after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_created_after(
        mut self,
        created_after: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_after = created_after;
        self
    }

    /// Sets the `created_before` query parameter.
    #[must_use]
    pub fn created_before(
        mut self,
        created_before: impl Into<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_before = Some(created_before.into());
        self
    }

    /// Sets the `created_before` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_created_before(
        mut self,
        created_before: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_before = created_before;
        self
    }

    /// Sets the `trial` query parameter.
    #[must_use]
    pub fn trial(mut self, trial: impl Into<TrialListParam>) -> Self {
        self.trial = Some(trial.into());
        self
    }

    /// Sets the `trial` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_trial(mut self, trial: Option<TrialListParam>) -> Self {
        self.trial = trial;
        self
    }

    /// Sets the `trial_ends_within_days` query parameter.
    #[must_use]
    pub fn trial_ends_within_days(mut self, trial_ends_within_days: impl Into<i32>) -> Self {
        self.trial_ends_within_days = Some(trial_ends_within_days.into());
        self
    }

    /// Sets the `trial_ends_within_days` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_trial_ends_within_days(mut self, trial_ends_within_days: Option<i32>) -> Self {
        self.trial_ends_within_days = trial_ends_within_days;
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

/// Query and header parameters of [`Subscriptions::create`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsCreateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`Subscriptions::activate`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsActivateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsActivateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`Subscriptions::cancel`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsCancelOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsCancelOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`Subscriptions::revoke_cancellation`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsRevokeCancellationOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SubscriptionsRevokeCancellationOptions {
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

/// Query and header parameters of [`Subscriptions::end_grant`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsEndGrantOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SubscriptionsEndGrantOptions {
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

/// Query and header parameters of [`Subscriptions::apply_offer`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsApplyOfferOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsApplyOfferOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The subscriptions API, from the client's
/// [`subscriptions`](crate::api::Meteroid::subscriptions).
#[derive(Clone)]
pub struct Subscriptions {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Subscriptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Subscriptions")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Subscriptions {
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

    /// The amendments API, with the options of this one.
    #[must_use]
    pub fn amendments(&self) -> super::SubscriptionsAmendments {
        super::SubscriptionsAmendments::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The coupons API, with the options of this one.
    #[must_use]
    pub fn coupons(&self) -> super::SubscriptionsCoupons {
        super::SubscriptionsCoupons::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The end term early API, with the options of this one.
    #[must_use]
    pub fn end_term_early(&self) -> super::SubscriptionsEndTermEarly {
        super::SubscriptionsEndTermEarly::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The levels API, with the options of this one.
    #[must_use]
    pub fn levels(&self) -> super::SubscriptionsLevels {
        super::SubscriptionsLevels::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The plan change API, with the options of this one.
    #[must_use]
    pub fn plan_change(&self) -> super::SubscriptionsPlanChange {
        super::SubscriptionsPlanChange::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The quantities API, with the options of this one.
    #[must_use]
    pub fn quantities(&self) -> super::SubscriptionsQuantities {
        super::SubscriptionsQuantities::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The scheduled changes API, with the options of this one.
    #[must_use]
    pub fn scheduled_changes(&self) -> super::SubscriptionsScheduledChanges {
        super::SubscriptionsScheduledChanges::new(self.cfg.clone())
            .with_options(self.options.clone())
    }

    /// The timeline API, with the options of this one.
    #[must_use]
    pub fn timeline(&self) -> super::SubscriptionsTimeline {
        super::SubscriptionsTimeline::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The trial API, with the options of this one.
    #[must_use]
    pub fn trial(&self) -> super::SubscriptionsTrial {
        super::SubscriptionsTrial::new(self.cfg.clone()).with_options(self.options.clone())
    }

    fn list_request(
        &self,
        options: impl Into<Option<SubscriptionsListOptions>>,
    ) -> crate::api::Call<crate::models::SubscriptionList> {
        let SubscriptionsListOptions {
            customer,
            plan,
            status,
            updated_after,
            created_after,
            created_before,
            trial,
            trial_ends_within_days,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/subscriptions")
            .with_optional_query_param("customer", customer)
            .with_optional_query_param("plan", plan)
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("updated_after", updated_after)
            .with_optional_query_param("created_after", created_after)
            .with_optional_query_param("created_before", created_before)
            .with_optional_query_param("trial", trial)
            .with_optional_query_param("trial_ends_within_days", trial_ends_within_days)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List subscriptions
    ///
    /// The tenant's subscriptions, newest first unless `order=asc`, paged by cursor, without what is
    /// read on a single one (charges, quantities, add-ons, coupons, schedule).
    ///
    /// `GET /api/v2/subscriptions`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`SubscriptionSummary`](crate::models::SubscriptionSummary) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<SubscriptionsListOptions>>,
    ) -> crate::api::PageCall<crate::models::SubscriptionList, crate::models::SubscriptionSummary>
    {
        static WALK: crate::api::pagination::Walk<SubscriptionsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: SubscriptionsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::SUBSCRIPTIONS_LIST,
            call,
        )
    }

    /// Create a subscription
    ///
    /// Puts a customer on a plan. It is sold in the customer's currency when the plan sells it, else
    /// in the plan's; a `currency` sent must match. A refused offer or coupon answers its code
    /// (`already_redeemed`, `not_redeemable`, `not_eligible`, `not_applicable`…) at `/offer` or
    /// `/coupons/*`. A retry with the same `Idempotency-Key` never creates a second subscription.
    ///
    /// `POST /api/v2/subscriptions`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_subscription: crate::models::CreateSubscription,
        options: SubscriptionsCreateOptions,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsCreateOptions { idempotency_key } = options;

        crate::request::Request::new(http::Method::POST, "/api/v2/subscriptions")
            .with_header_param("Idempotency-Key", &idempotency_key)
            .with_body_param(create_subscription)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a subscription
    ///
    /// By id, or by the external id it was created with.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::Subscription> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Update a subscription
    ///
    /// A JSON merge patch: a field left out is unchanged, `null` clears it. `custom_properties`
    /// merge; `entitlement_overrides` is replaced whole; the resource changes only before
    /// activation. An end date inside a billed period is a cancellation on that date. A refused
    /// patch changes nothing. Change the plan, charges and seats through the change endpoints.
    ///
    /// `PATCH /api/v2/subscriptions/{id_or_external_id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        update_subscription: crate::models::UpdateSubscription,
    ) -> crate::api::Call<crate::models::Subscription> {
        crate::request::Request::new(
            http::Method::PATCH,
            "/api/v2/subscriptions/{id_or_external_id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(update_subscription)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Activate a subscription
    ///
    /// Starts a subscription created with `activation: manual`, as its start date would have: it
    /// opens its first period and bills it, unless a free trial defers billing to the trial's end.
    /// The change result names the invoice issued, if any. An `Idempotency-Key` is required.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/activate`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn activate(
        &self,
        id_or_external_id: &str,
        options: SubscriptionsActivateOptions,
    ) -> crate::api::Call<crate::models::ChangeResult> {
        let SubscriptionsActivateOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/activate",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Cancel a subscription
    ///
    /// `immediate` (the period settles through now), at `period_end`, or on a `date` (today or
    /// later, not after the subscription's end). An immediate cancellation answers the final invoice
    /// and its credit note. A new cancellation replaces a scheduled one; `POST …/cancel/revoke`
    /// revokes it. An ended subscription is refused (`409`). Dated before the day its contract term
    /// lets it end, a lock-in refuses it (`409`); a term
    /// with an early-termination fee bills it on the final invoice and keeps the period billed in
    /// advance.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/cancel`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn cancel(
        &self,
        id_or_external_id: &str,
        cancel_subscription: crate::models::CancelSubscription,
        options: SubscriptionsCancelOptions,
    ) -> crate::api::Call<crate::models::ChangeResult> {
        let SubscriptionsCancelOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/cancel",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(cancel_subscription)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview a cancellation
    ///
    /// When the cancellation would take effect, and what it would issue: the invoice settling the
    /// period it ends (what was consumed until then) and the credit note giving back the time billed
    /// in advance after it, each as the facts with the ending laid over them price it. One that
    /// cannot be priced is left out and named in `missing` (`incomplete: true`). A cancellation
    /// ending its contract term early reads what that bills (`early_termination`), its fee and the
    /// milestones it bills on the final invoice.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/cancel/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn preview_cancellation(
        &self,
        id_or_external_id: &str,
        cancel_subscription: crate::models::CancelSubscription,
    ) -> crate::api::Call<crate::models::ChangePreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/cancel/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(cancel_subscription)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Revoke a cancellation
    ///
    /// Withdraws the cancellation waiting for its date: the subscription renews again. The same as
    /// `DELETE …/scheduled-changes/{id}` with the cancellation's id, without listing them first.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/cancel/revoke`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn revoke_cancellation(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<SubscriptionsRevokeCancellationOptions>>,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsRevokeCancellationOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/cancel/revoke",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// End a subscription's grant
    ///
    /// Ends one grant of the subscription's offer now:
    /// - a discount stops applying to invoices finalized from now; issued ones keep it;
    /// - credit ends, the rest lapsing as at expiry;
    /// - an entitlement or a dated add-on's free window ends today.
    ///
    /// Sends `offer.grant_ended` once, reason `revoked`. On a subscription not started, a grant that
    /// applied nothing yet is refused (`not_applicable`): cancel the subscription instead.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/grants/{id}/end`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn end_grant(
        &self,
        id_or_external_id: &str,
        id: impl Into<crate::models::OfferGrantId>,
        options: impl Into<Option<SubscriptionsEndGrantOptions>>,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsEndGrantOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/grants/{id}/end",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", Into::<crate::models::OfferGrantId>::into(id))
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Apply an offer to a subscription
    ///
    /// Plan feature.
    ///
    /// Gives a running subscription (active or in its trial, no cancellation or plan change pending)
    /// a catalog offer's grants now: from today, its discounts from the next period, the period in
    /// course billed as it is. Refused for an offer with a trial, one the subscription has, one the
    /// customer was already given, or discounts that would start after the subscription's end.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/offers`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn apply_offer(
        &self,
        id_or_external_id: &str,
        apply_offer: crate::models::ApplyOffer,
        options: SubscriptionsApplyOfferOptions,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsApplyOfferOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/offers",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(apply_offer)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a subscription's upcoming invoice
    ///
    /// The next invoice as it would be issued today; nothing is written. It holds the next period's
    /// fixed charges, this period's usage so far, discounts, tax and any scheduled change. Applied
    /// credit is an estimate. For where usage is heading, read the subscription's usage
    /// (`projected_costs`). Counts towards the usage reads' rate limit.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/upcoming-invoice`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 429, 500, 503).
    pub fn retrieve_upcoming_invoice(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::UpcomingInvoice> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/upcoming-invoice",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
