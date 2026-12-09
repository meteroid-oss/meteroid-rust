// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CheckoutSessions::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CheckoutSessionsListOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
    /// The customer's id, or its external id.
    pub customer: Option<String>,
    /// Only the sessions of this subscription, by id or external id: the one an `on_checkout`
    /// subscription was created with, or one that created it.
    pub subscription: Option<String>,
    /// Only the sessions in one of these statuses: repeat the parameter for several
    /// (`?status=created&status=awaiting_payment`).
    pub status: Option<Vec<CheckoutStatus>>,
}

impl CheckoutSessionsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            limit: None,
            after: None,
            order: None,
            customer: None,
            subscription: None,
            status: None,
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

    /// Sets the `subscription` query parameter.
    #[must_use]
    pub fn subscription(mut self, subscription: impl Into<String>) -> Self {
        self.subscription = Some(subscription.into());
        self
    }

    /// Sets the `subscription` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_subscription(mut self, subscription: Option<String>) -> Self {
        self.subscription = subscription;
        self
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<CheckoutStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<CheckoutStatus>>) -> Self {
        self.status = status;
        self
    }
}

/// Query and header parameters of [`CheckoutSessions::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CheckoutSessionsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CheckoutSessionsCreateOptions {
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

/// Query and header parameters of [`CheckoutSessions::cancel`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CheckoutSessionsCancelOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CheckoutSessionsCancelOptions {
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

/// Query and header parameters of [`CheckoutSessions::complete`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CheckoutSessionsCompleteOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CheckoutSessionsCompleteOptions {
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

/// The checkout sessions API, from the client's
/// [`checkout_sessions`](crate::api::Meteroid::checkout_sessions).
#[derive(Clone)]
pub struct CheckoutSessions {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CheckoutSessions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckoutSessions")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CheckoutSessions {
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
        options: impl Into<Option<CheckoutSessionsListOptions>>,
    ) -> crate::api::Call<crate::models::CheckoutSessionList> {
        let CheckoutSessionsListOptions {
            limit,
            after,
            order,
            customer,
            subscription,
            status,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/checkout-sessions")
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_optional_query_param("customer", customer)
            .with_optional_query_param("subscription", subscription)
            .with_optional_exploded_query_param("status", status)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List checkout sessions
    ///
    /// The tenant's plan checkouts, newest first unless `order=asc`, paged by cursor, without their
    /// page (`url`, read on a single one). Top-up checkouts are not listed.
    ///
    /// `GET /api/v2/checkout-sessions`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`CheckoutSession`](crate::models::CheckoutSession) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<CheckoutSessionsListOptions>>,
    ) -> crate::api::PageCall<crate::models::CheckoutSessionList, crate::models::CheckoutSession>
    {
        static WALK: crate::api::pagination::Walk<CheckoutSessionsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: CheckoutSessionsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CHECKOUT_SESSIONS_LIST,
            call,
        )
    }

    /// Create a checkout session
    ///
    /// A hosted checkout of a plan for a customer, checked as `POST /subscriptions` checks a
    /// subscription. The customer pays on `url`, which creates the subscription. Expires in an hour
    /// unless `expires_in_hours` says otherwise.
    ///
    /// `POST /api/v2/checkout-sessions`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_checkout_session: crate::models::CreateCheckoutSession,
        options: impl Into<Option<CheckoutSessionsCreateOptions>>,
    ) -> crate::api::Call<crate::models::CheckoutSession> {
        let CheckoutSessionsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/checkout-sessions")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_checkout_session)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a checkout session
    ///
    /// With its hosted page while the customer can pay.
    ///
    /// `GET /api/v2/checkout-sessions/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::CheckoutSession> {
        crate::request::Request::new(http::Method::GET, "/api/v2/checkout-sessions/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Cancel a checkout session
    ///
    /// Only while the customer has not paid (`created` or `awaiting_payment`); its page then
    /// refuses the payment.
    ///
    /// `POST /api/v2/checkout-sessions/{id}/cancel`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn cancel(
        &self,
        id: &str,
        options: impl Into<Option<CheckoutSessionsCancelOptions>>,
    ) -> crate::api::Call<crate::models::CheckoutSession> {
        let CheckoutSessionsCancelOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/checkout-sessions/{id}/cancel")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Complete a checkout on the test gateway
    ///
    /// Pays a checkout as its hosted page would, with a new test card that succeeds, for the amount
    /// the page shows: what the customer's payment does follows, its subscription created
    /// (`on_checkout`: activated), its plan changed or its add-ons bought. For tests and server-side
    /// integrations on a test instance: only a checkout whose customer pays by card on the test
    /// gateway is completed this way.
    ///
    /// `POST /api/v2/checkout-sessions/{id}/complete`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn complete(
        &self,
        id: &str,
        options: impl Into<Option<CheckoutSessionsCompleteOptions>>,
    ) -> crate::api::Call<crate::models::CheckoutSession> {
        let CheckoutSessionsCompleteOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/checkout-sessions/{id}/complete",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
