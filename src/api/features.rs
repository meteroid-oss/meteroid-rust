// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Features::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeaturesListOptions {
    /// Only the features of this product, by code or id.
    pub product: Option<String>,
    /// Only the features of these statuses (repeatable); archived ones are left out unless
    /// asked.
    pub status: Option<Vec<FeatureStatus>>,
    /// The archived features too; refused with `status`, which lists `archived` itself.
    pub include_archived: Option<bool>,
    /// Only the features applying per this resource type (by code or id), or `customer`.
    pub applies_per: Option<String>,
    /// Only the limits counted this way: `events`, `app` or `credits`.
    pub counted_by: Option<LimitCountedBy>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl FeaturesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            product: None,
            status: None,
            include_archived: None,
            applies_per: None,
            counted_by: None,
            limit: None,
            after: None,
            order: None,
        }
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

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<FeatureStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<FeatureStatus>>) -> Self {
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

    /// Sets the `applies_per` query parameter.
    #[must_use]
    pub fn applies_per(mut self, applies_per: impl Into<String>) -> Self {
        self.applies_per = Some(applies_per.into());
        self
    }

    /// Sets the `applies_per` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_applies_per(mut self, applies_per: Option<String>) -> Self {
        self.applies_per = applies_per;
        self
    }

    /// Sets the `counted_by` query parameter.
    #[must_use]
    pub fn counted_by(mut self, counted_by: impl Into<LimitCountedBy>) -> Self {
        self.counted_by = Some(counted_by.into());
        self
    }

    /// Sets the `counted_by` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_counted_by(mut self, counted_by: Option<LimitCountedBy>) -> Self {
        self.counted_by = counted_by;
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

/// Query and header parameters of [`Features::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeaturesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeaturesCreateOptions {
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

/// Query and header parameters of [`Features::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeaturesArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeaturesArchiveOptions {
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

/// Query and header parameters of [`Features::disable`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeaturesDisableOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeaturesDisableOptions {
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

/// Query and header parameters of [`Features::enable`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeaturesEnableOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeaturesEnableOptions {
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

/// Query and header parameters of [`Features::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct FeaturesUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl FeaturesUnarchiveOptions {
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

/// The features API, from the client's
/// [`features`](crate::api::Meteroid::features).
#[derive(Clone)]
pub struct Features {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Features {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Features")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Features {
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
        options: impl Into<Option<FeaturesListOptions>>,
    ) -> crate::api::Call<crate::models::FeatureList> {
        let FeaturesListOptions {
            product,
            status,
            include_archived,
            applies_per,
            counted_by,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/features")
            .with_optional_query_param("product", product)
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("include_archived", include_archived)
            .with_optional_query_param("applies_per", applies_per)
            .with_optional_query_param("counted_by", counted_by)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List features
    ///
    /// The tenant's features, newest first unless `order=asc`, paged by cursor: the active and
    /// disabled ones, or
    /// those of `status` (`archived` to list the archived ones).
    ///
    /// `GET /api/v2/features`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Feature`](crate::models::Feature) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<FeaturesListOptions>>,
    ) -> crate::api::PageCall<crate::models::FeatureList, crate::models::Feature> {
        static WALK: crate::api::pagination::Walk<FeaturesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: FeaturesListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::FEATURES_LIST,
            call,
        )
    }

    /// Create a feature
    ///
    /// The feature, the managed quantity its limit counts per unit of and its default rows, in one
    /// transaction.
    ///
    /// `POST /api/v2/features`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_feature: crate::models::CreateFeature,
        options: impl Into<Option<FeaturesCreateOptions>>,
    ) -> crate::api::Call<crate::models::Feature> {
        let FeaturesCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/features")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_feature)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a feature
    ///
    /// By id, or by code: the live feature holding it, else the archived one that had it.
    ///
    /// `GET /api/v2/features/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 429, 500, 503).
    pub fn retrieve(&self, id_or_code: &str) -> crate::api::Call<crate::models::Feature> {
        crate::request::Request::new(http::Method::GET, "/api/v2/features/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a feature
    ///
    /// A JSON merge patch of the feature as written, its fields, its quantity and its defaults in
    /// one transaction. Its type, value type, counting and metric are fixed (`422 invalid` when sent
    /// otherwise); an option a row still holds cannot be removed; `applies_per` changes only while
    /// the feature has no rows.
    ///
    /// `PATCH /api/v2/features/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_code: &str,
        update_feature: crate::models::UpdateFeature,
    ) -> crate::api::Call<crate::models::Feature> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/features/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(update_feature)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a feature
    ///
    /// It entitles no one, its code is free for a new feature, and it and its rows are hidden until
    /// it is unarchived. Archiving an archived feature changes nothing.
    ///
    /// `POST /api/v2/features/{id_or_code}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<FeaturesArchiveOptions>>,
    ) -> crate::api::Call<crate::models::Feature> {
        let FeaturesArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/features/{id_or_code}/archive")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Disable a feature
    ///
    /// It entitles no one; its rows and code stay. Disabling a disabled feature changes nothing.
    ///
    /// `POST /api/v2/features/{id_or_code}/disable`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn disable(
        &self,
        id_or_code: &str,
        options: impl Into<Option<FeaturesDisableOptions>>,
    ) -> crate::api::Call<crate::models::Feature> {
        let FeaturesDisableOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/features/{id_or_code}/disable")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Enable a feature
    ///
    /// A disabled feature entitles again. Enabling an active feature changes nothing.
    ///
    /// `POST /api/v2/features/{id_or_code}/enable`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn enable(
        &self,
        id_or_code: &str,
        options: impl Into<Option<FeaturesEnableOptions>>,
    ) -> crate::api::Call<crate::models::Feature> {
        let FeaturesEnableOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/features/{id_or_code}/enable")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Unarchive a feature
    ///
    /// Active again with its rows. By id, or by the code it had; `409 code_taken` while a live
    /// feature holds that code. Unarchiving a feature not archived changes nothing.
    ///
    /// `POST /api/v2/features/{id_or_code}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<FeaturesUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::Feature> {
        let FeaturesUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/features/{id_or_code}/unarchive",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
