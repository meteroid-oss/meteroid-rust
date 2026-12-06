// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`ResourceTypes::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ResourceTypesListOptions {
    /// Archived types too.
    pub include_archived: Option<bool>,
}

impl ResourceTypesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            include_archived: None,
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
}

/// Query and header parameters of [`ResourceTypes::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ResourceTypesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ResourceTypesCreateOptions {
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

/// Query and header parameters of [`ResourceTypes::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ResourceTypesArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ResourceTypesArchiveOptions {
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

/// Query and header parameters of [`ResourceTypes::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ResourceTypesUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ResourceTypesUnarchiveOptions {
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

/// The resource types API, from the client's
/// [`resource_types`](crate::api::Meteroid::resource_types).
#[derive(Clone)]
pub struct ResourceTypes {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for ResourceTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResourceTypes")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl ResourceTypes {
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

    /// List resource types
    ///
    /// The tenant's resource types, by code; archived ones only with `include_archived`. A tenant
    /// has few, so the list is not paged.
    ///
    /// `GET /api/v2/resource-types`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<ResourceTypesListOptions>>,
    ) -> crate::api::Call<crate::models::ResourceTypeList> {
        let ResourceTypesListOptions { include_archived } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/resource-types")
            .with_optional_query_param("include_archived", include_archived)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Create a resource type
    ///
    /// A type of what customers have several of, with the keys identifying one (unique across the
    /// tenant's types: one another type holds is `409 key_taken`) and its attributes' closed lists
    /// of values. Its code is immutable.
    ///
    /// `POST /api/v2/resource-types`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_resource_type: crate::models::CreateResourceType,
        options: impl Into<Option<ResourceTypesCreateOptions>>,
    ) -> crate::api::Call<crate::models::ResourceType> {
        let ResourceTypesCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/resource-types")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_resource_type)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a resource type
    ///
    /// A resource type, by id or code, archived or not.
    ///
    /// `GET /api/v2/resource-types/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id_or_code: &str) -> crate::api::Call<crate::models::ResourceType> {
        crate::request::Request::new(http::Method::GET, "/api/v2/resource-types/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a resource type
    ///
    /// A merge patch: its names, keys and attributes, each list replaced whole. Keys are checked as
    /// on create; removing an attribute value a resource or a row's condition uses is refused, the
    /// uses listed.
    ///
    /// `PATCH /api/v2/resource-types/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_code: &str,
        update_resource_type: crate::models::UpdateResourceType,
    ) -> crate::api::Call<crate::models::ResourceType> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/resource-types/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(update_resource_type)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a resource type
    ///
    /// It still resolves in checks, its resources and rows keep working; it takes no new resource
    /// nor row.
    ///
    /// `POST /api/v2/resource-types/{id_or_code}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<ResourceTypesArchiveOptions>>,
    ) -> crate::api::Call<crate::models::ResourceType> {
        let ResourceTypesArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/resource-types/{id_or_code}/archive",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Unarchive a resource type
    ///
    /// It takes new resources and rows again.
    ///
    /// `POST /api/v2/resource-types/{id_or_code}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<ResourceTypesUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::ResourceType> {
        let ResourceTypesUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/resource-types/{id_or_code}/unarchive",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
