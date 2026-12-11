// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`FeatureRequests::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeatureRequestsListOptions {
    /// Only those in one of these statuses: repeat the parameter for several.
    pub status: Option<Vec<FeatureRequestStatus>>,
    /// Only the customer's (id or external id).
    pub customer: Option<String>,
    /// Only those asking for this feature (code or id).
    pub feature: Option<String>,
    /// Only those asking for this plan (code or id).
    pub plan: Option<String>,
    /// Only those asking for this add-on (code or id).
    pub add_on: Option<String>,
    /// Only those asking for this product (code or id).
    pub product: Option<String>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl FeatureRequestsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status: None,
            customer: None,
            feature: None,
            plan: None,
            add_on: None,
            product: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<FeatureRequestStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<FeatureRequestStatus>>) -> Self {
        self.status = status;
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

    /// Sets the `feature` query parameter.
    #[must_use]
    pub fn feature(mut self, feature: impl Into<String>) -> Self {
        self.feature = Some(feature.into());
        self
    }

    /// Sets the `feature` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_feature(mut self, feature: Option<String>) -> Self {
        self.feature = feature;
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

    /// Sets the `add_on` query parameter.
    #[must_use]
    pub fn add_on(mut self, add_on: impl Into<String>) -> Self {
        self.add_on = Some(add_on.into());
        self
    }

    /// Sets the `add_on` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_add_on(mut self, add_on: Option<String>) -> Self {
        self.add_on = add_on;
        self
    }

    /// Sets the `product` query parameter.
    #[must_use]
    pub fn product(mut self, product: impl Into<String>) -> Self {
        self.product = Some(product.into());
        self
    }

    /// Sets the `product` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_product(mut self, product: Option<String>) -> Self {
        self.product = product;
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

/// Query and header parameters of [`FeatureRequests::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeatureRequestsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeatureRequestsCreateOptions {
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

/// Query and header parameters of [`FeatureRequests::accept`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeatureRequestsAcceptOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeatureRequestsAcceptOptions {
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

/// Query and header parameters of [`FeatureRequests::decline`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeatureRequestsDeclineOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeatureRequestsDeclineOptions {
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

/// The feature requests API, from the client's
/// [`feature_requests`](crate::api::Meteroid::feature_requests).
#[derive(Clone)]
pub struct FeatureRequests {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for FeatureRequests {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FeatureRequests")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl FeatureRequests {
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
        options: impl Into<Option<FeatureRequestsListOptions>>,
    ) -> crate::api::Call<crate::models::FeatureRequestList> {
        let FeatureRequestsListOptions {
            status,
            customer,
            feature,
            plan,
            add_on,
            product,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/feature-requests")
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("customer", customer)
            .with_optional_query_param("feature", feature)
            .with_optional_query_param("plan", plan)
            .with_optional_query_param("add_on", add_on)
            .with_optional_query_param("product", product)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List feature requests
    ///
    /// Plan feature.
    ///
    /// Newest first unless `order=asc`; filter by status, customer or feature.
    ///
    /// `GET /api/v2/feature-requests`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`FeatureRequest`](crate::models::FeatureRequest) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<FeatureRequestsListOptions>>,
    ) -> crate::api::PageCall<crate::models::FeatureRequestList, crate::models::FeatureRequest>
    {
        static WALK: crate::api::pagination::Walk<FeatureRequestsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: FeatureRequestsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::FEATURE_REQUESTS_LIST,
            call,
        )
    }

    /// Create a feature request
    ///
    /// Plan feature.
    ///
    /// A customer asks for features (access, a trial with `trial_days`, or more of a limit with
    /// `value`), a plan, an add-on or a product. It lands on the customer, open, and sends
    /// `feature_request.created`.
    ///
    /// `POST /api/v2/feature-requests`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_feature_request: crate::models::CreateFeatureRequest,
        options: impl Into<Option<FeatureRequestsCreateOptions>>,
    ) -> crate::api::Call<crate::models::FeatureRequest> {
        let FeatureRequestsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/feature-requests")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_feature_request)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a feature request
    ///
    /// Plan feature.
    ///
    /// `GET /api/v2/feature-requests/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::FeatureRequest> {
        crate::request::Request::new(http::Method::GET, "/api/v2/feature-requests/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Accept a feature request
    ///
    /// Plan feature.
    ///
    /// Grants a customer override per feature in `grants` (every feature as asked when left out)
    /// and sends `feature_request.resolved`. The customer is emailed only with `notify_customer`.
    ///
    /// `POST /api/v2/feature-requests/{id}/accept`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn accept(
        &self,
        id: &str,
        accept_feature_request: crate::models::AcceptFeatureRequest,
        options: impl Into<Option<FeatureRequestsAcceptOptions>>,
    ) -> crate::api::Call<crate::models::FeatureRequest> {
        let FeatureRequestsAcceptOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/feature-requests/{id}/accept")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(accept_feature_request)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Decline a feature request
    ///
    /// Plan feature.
    ///
    /// Sends `feature_request.resolved`. The customer is emailed only with `notify_customer`.
    ///
    /// `POST /api/v2/feature-requests/{id}/decline`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn decline(
        &self,
        id: &str,
        decline_feature_request: crate::models::DeclineFeatureRequest,
        options: impl Into<Option<FeatureRequestsDeclineOptions>>,
    ) -> crate::api::Call<crate::models::FeatureRequest> {
        let FeatureRequestsDeclineOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/feature-requests/{id}/decline")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(decline_feature_request)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
