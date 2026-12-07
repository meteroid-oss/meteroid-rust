// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Resources::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ResourcesListOptions {
    /// Only resources of this type, by code or id.
    pub r#type: Option<String>,
    /// Archived resources are left out unless asked.
    pub include_archived: Option<bool>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl ResourcesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            r#type: None,
            include_archived: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `type` query parameter.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<String>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }

    /// Sets the `type` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_type(mut self, r#type: Option<String>) -> Self {
        self.r#type = r#type;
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

/// Query and header parameters of [`Resources::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ResourcesArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ResourcesArchiveOptions {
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

/// Query and header parameters of [`Resources::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ResourcesUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ResourcesUnarchiveOptions {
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

/// The resources API, from the client's
/// [`resources`](crate::api::Meteroid::resources).
#[derive(Clone)]
pub struct Resources {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Resources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Resources")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Resources {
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
        options: impl Into<Option<ResourcesListOptions>>,
    ) -> crate::api::Call<crate::models::ResourceList> {
        let ResourcesListOptions {
            r#type,
            include_archived,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/resources",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("type", r#type)
        .with_optional_query_param("include_archived", include_archived)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_optional_query_param("order", order)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's resources
    ///
    /// Its stored resources newest first unless `order=asc`, paged by cursor.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/resources`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Resource`](crate::models::Resource) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<ResourcesListOptions>>,
    ) -> crate::api::PageCall<crate::models::ResourceList, crate::models::Resource> {
        static WALK: crate::api::pagination::Walk<ResourcesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call =
            move |options: ResourcesListOptions| this.list_request(&id_or_external_id, options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::RESOURCES_LIST,
            call,
        )
    }

    /// Get a customer's resource
    ///
    /// One of the customer's stored resources, by its type's code and its key value, archived or
    /// not.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/resources/{type}/{key}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
        r#type: &str,
        key: &str,
    ) -> crate::api::Call<crate::models::Resource> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/resources/{type}/{key}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("type", r#type)
        .with_path_param("key", key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Store a customer's resource
    ///
    /// Creates the resource (`201`) or replaces its name and attributes (`200`); its archive is
    /// unchanged. Up to 10,000 per customer and type.
    ///
    /// `PUT /api/v2/customers/{id_or_external_id}/resources/{type}/{key}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        r#type: &str,
        key: &str,
        put_resource: crate::models::PutResource,
    ) -> crate::api::Call<crate::models::Resource> {
        crate::request::Request::new(
            http::Method::PUT,
            "/api/v2/customers/{id_or_external_id}/resources/{type}/{key}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("type", r#type)
        .with_path_param("key", key)
        .with_body_param(put_resource)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Delete a customer's resource
    ///
    /// Refused while a subscription (not aborted), a quote, a checkout session or an override, current
    /// or past, names it: archive it instead.
    ///
    /// `DELETE /api/v2/customers/{id_or_external_id}/resources/{type}/{key}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 429, 500, 503).
    pub fn delete(&self, id_or_external_id: &str, r#type: &str, key: &str) -> crate::api::Call<()> {
        crate::request::Request::new(
            http::Method::DELETE,
            "/api/v2/customers/{id_or_external_id}/resources/{type}/{key}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("type", r#type)
        .with_path_param("key", key)
        .with_options(&self.options)
        .empty(&self.cfg)
    }

    /// Archive a customer's resource
    ///
    /// It still resolves in checks, and what names it keeps working.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/resources/{type}/{key}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_external_id: &str,
        r#type: &str,
        key: &str,
        options: impl Into<Option<ResourcesArchiveOptions>>,
    ) -> crate::api::Call<crate::models::Resource> {
        let ResourcesArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/resources/{type}/{key}/archive",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("type", r#type)
        .with_path_param("key", key)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Unarchive a customer's resource
    ///
    /// It can be named by new subscriptions, quotes, checkout sessions and overrides again.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/resources/{type}/{key}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_external_id: &str,
        r#type: &str,
        key: &str,
        options: impl Into<Option<ResourcesUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::Resource> {
        let ResourcesUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/resources/{type}/{key}/unarchive",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("type", r#type)
        .with_path_param("key", key)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
