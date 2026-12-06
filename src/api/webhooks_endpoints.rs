// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`WebhooksEndpoints::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksEndpointsListOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first. Send the same one with each
    /// page's cursor.
    pub order: Option<Order>,
}

impl WebhooksEndpointsListOptions {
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

/// Query and header parameters of [`WebhooksEndpoints::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksEndpointsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl WebhooksEndpointsCreateOptions {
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

/// Query and header parameters of [`WebhooksEndpoints::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksEndpointsArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl WebhooksEndpointsArchiveOptions {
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

/// Query and header parameters of [`WebhooksEndpoints::list_deliveries`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksEndpointsListDeliveriesOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`). Here a cursor expires with its delivery, purged
    /// after 30 days by default (`WEBHOOK_RETENTION_DAYS` when self-hosted, 2 at least).
    pub after: Option<String>,
    /// Only the deliveries in one of these states: repeat the parameter for several
    /// (`?status=pending&status=failed`).
    pub status: Option<Vec<DeliveryStatus>>,
}

impl WebhooksEndpointsListDeliveriesOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            limit: None,
            after: None,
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

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<DeliveryStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<DeliveryStatus>>) -> Self {
        self.status = status;
        self
    }
}

/// Query and header parameters of [`WebhooksEndpoints::rotate_secret`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksEndpointsRotateSecretOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl WebhooksEndpointsRotateSecretOptions {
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

/// Query and header parameters of [`WebhooksEndpoints::test`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksEndpointsTestOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl WebhooksEndpointsTestOptions {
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

/// The webhooks endpoints API, from
/// [`Webhooks::endpoints`](crate::api::Webhooks::endpoints).
#[derive(Clone)]
pub struct WebhooksEndpoints {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for WebhooksEndpoints {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhooksEndpoints")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl WebhooksEndpoints {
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
        options: impl Into<Option<WebhooksEndpointsListOptions>>,
    ) -> crate::api::Call<crate::models::WebhookEndpointList> {
        let WebhooksEndpointsListOptions {
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/webhooks/endpoints")
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List webhook endpoints
    ///
    /// The tenant's endpoints, newest first unless `order=asc`, paged by cursor (a tenant has 50 at
    /// most).
    ///
    /// `GET /api/v2/webhooks/endpoints`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`WebhookEndpoint`](crate::models::WebhookEndpoint) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<WebhooksEndpointsListOptions>>,
    ) -> crate::api::PageCall<crate::models::WebhookEndpointList, crate::models::WebhookEndpoint>
    {
        static WALK: crate::api::pagination::Walk<WebhooksEndpointsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: WebhooksEndpointsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::WEBHOOKS_ENDPOINTS_LIST,
            call,
        )
    }

    /// Create a webhook endpoint
    ///
    /// Answers the endpoint with its signing secret. A retry under the same `Idempotency-Key` does
    /// not create another, and answers `409 idempotency_response_not_kept` naming it, never the
    /// secret again: read it with `GET …/secret`. Its
    /// `api_version` is the request's `Meteroid-Version`, or the latest version when the request
    /// sends none: its payloads keep that shape until it is changed.
    ///
    /// `POST /api/v2/webhooks/endpoints`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_webhook_endpoint: crate::models::CreateWebhookEndpoint,
        options: impl Into<Option<WebhooksEndpointsCreateOptions>>,
    ) -> crate::api::Call<crate::models::CreatedWebhookEndpoint> {
        let WebhooksEndpointsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/webhooks/endpoints")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_webhook_endpoint)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a webhook endpoint
    ///
    /// An archived endpoint is not found. Its signing secret is read with `GET …/secret`.
    ///
    /// `GET /api/v2/webhooks/endpoints/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::WebhookEndpoint> {
        crate::request::Request::new(http::Method::GET, "/api/v2/webhooks/endpoints/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a webhook endpoint
    ///
    /// A JSON merge patch. Enabling an endpoint again (`disabled: false`) resets its failure count;
    /// one whose sensitive header has no value cannot be enabled. `api_version` pins its payloads to
    /// another published version: the events after the patch are rendered at it, those already
    /// queued keep the shape they were rendered in.
    ///
    /// `PATCH /api/v2/webhooks/endpoints/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id: &str,
        update_webhook_endpoint: crate::models::UpdateWebhookEndpoint,
    ) -> crate::api::Call<crate::models::WebhookEndpoint> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/webhooks/endpoints/{id}")
            .with_path_param("id", id)
            .with_body_param(update_webhook_endpoint)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a webhook endpoint
    ///
    /// It receives nothing from then on: its pending deliveries are cancelled, and it is no longer
    /// read, listed or counted against the tenant's 50. Answers the endpoint archived; archiving is
    /// final.
    ///
    /// `POST /api/v2/webhooks/endpoints/{id}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id: &str,
        options: impl Into<Option<WebhooksEndpointsArchiveOptions>>,
    ) -> crate::api::Call<crate::models::WebhookEndpoint> {
        let WebhooksEndpointsArchiveOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/webhooks/endpoints/{id}/archive",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    fn list_deliveries_request(
        &self,
        id: &str,
        options: impl Into<Option<WebhooksEndpointsListDeliveriesOptions>>,
    ) -> crate::api::Call<crate::models::WebhookDeliveryList> {
        let WebhooksEndpointsListDeliveriesOptions {
            limit,
            after,
            status,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/webhooks/endpoints/{id}/deliveries",
        )
        .with_path_param("id", id)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_optional_exploded_query_param("status", status)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a webhook endpoint's deliveries
    ///
    /// Newest first, paged by cursor; narrowed to some `status`es.
    ///
    /// `GET /api/v2/webhooks/endpoints/{id}/deliveries`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`WebhookDelivery`](crate::models::WebhookDelivery) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_deliveries(
        &self,
        id: &str,
        options: impl Into<Option<WebhooksEndpointsListDeliveriesOptions>>,
    ) -> crate::api::PageCall<crate::models::WebhookDeliveryList, crate::models::WebhookDelivery>
    {
        static WALK: crate::api::pagination::Walk<WebhooksEndpointsListDeliveriesOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id = id.to_string();
        let this = self.clone();
        let call = move |options: WebhooksEndpointsListDeliveriesOptions| {
            this.list_deliveries_request(&id, options)
        };
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::WEBHOOKS_ENDPOINTS_LIST_DELIVERIES,
            call,
        )
    }

    /// Rotate a webhook endpoint's signing secret
    ///
    /// The secret it replaces signs beside the new one for 24 hours, as does every secret rotated
    /// out within those 24 hours, so a consumer rolls over without dropping events however often it
    /// rotates (10 such secrets at most: past that, rotate again once the oldest expires). A retry
    /// under the same `Idempotency-Key` rotates once and does not answer the secret again: read it
    /// with `GET …/secret`.
    ///
    /// `POST /api/v2/webhooks/endpoints/{id}/rotate-secret`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn rotate_secret(
        &self,
        id: &str,
        options: impl Into<Option<WebhooksEndpointsRotateSecretOptions>>,
    ) -> crate::api::Call<crate::models::WebhookSecret> {
        let WebhooksEndpointsRotateSecretOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/webhooks/endpoints/{id}/rotate-secret",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a webhook endpoint's signing secret
    ///
    /// The current secret, the one a delivery's first signature is made with. A secret rotated out
    /// within the last 24 hours still signs beside it but is not read back.
    ///
    /// `GET /api/v2/webhooks/endpoints/{id}/secret`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve_secret(&self, id: &str) -> crate::api::Call<crate::models::WebhookSecret> {
        crate::request::Request::new(http::Method::GET, "/api/v2/webhooks/endpoints/{id}/secret")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Send a test event
    ///
    /// Queues one `webhook.test` event for the endpoint at once, signed as every delivery is: in
    /// v2's envelope `{id, type, created_at, api_version, data: {endpoint}}` for an endpoint at a v2
    /// version, in v1's payload for one created through v1. Its delivery is `manual`, read and
    /// resent as any other; it is never listed among the events. Refused while the endpoint is
    /// disabled.
    ///
    /// `POST /api/v2/webhooks/endpoints/{id}/test`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn test(
        &self,
        id: &str,
        options: impl Into<Option<WebhooksEndpointsTestOptions>>,
    ) -> crate::api::Call<crate::models::WebhookDelivery> {
        let WebhooksEndpointsTestOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/webhooks/endpoints/{id}/test")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
