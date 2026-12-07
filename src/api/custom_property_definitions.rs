// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CustomPropertyDefinitions::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomPropertyDefinitionsListOptions {
    /// Only the definitions of this entity type.
    pub entity_type: Option<CustomPropertyEntity>,
    /// Archived definitions too.
    pub include_archived: Option<bool>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl CustomPropertyDefinitionsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entity_type: None,
            include_archived: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `entity_type` query parameter.
    #[must_use]
    pub fn entity_type(mut self, entity_type: impl Into<CustomPropertyEntity>) -> Self {
        self.entity_type = Some(entity_type.into());
        self
    }

    /// Sets the `entity_type` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_entity_type(mut self, entity_type: Option<CustomPropertyEntity>) -> Self {
        self.entity_type = entity_type;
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

/// Query and header parameters of [`CustomPropertyDefinitions::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomPropertyDefinitionsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomPropertyDefinitionsCreateOptions {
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

/// Query and header parameters of [`CustomPropertyDefinitions::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomPropertyDefinitionsArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomPropertyDefinitionsArchiveOptions {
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

/// Query and header parameters of [`CustomPropertyDefinitions::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomPropertyDefinitionsUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomPropertyDefinitionsUnarchiveOptions {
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

/// The custom property definitions API, from the client's
/// [`custom_property_definitions`](crate::api::Meteroid::custom_property_definitions).
#[derive(Clone)]
pub struct CustomPropertyDefinitions {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CustomPropertyDefinitions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomPropertyDefinitions")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CustomPropertyDefinitions {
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
        options: impl Into<Option<CustomPropertyDefinitionsListOptions>>,
    ) -> crate::api::Call<crate::models::CustomPropertyDefinitionList> {
        let CustomPropertyDefinitionsListOptions {
            entity_type,
            include_archived,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/custom-property-definitions")
            .with_optional_query_param("entity_type", entity_type)
            .with_optional_query_param("include_archived", include_archived)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List custom property definitions
    ///
    /// The tenant's definitions newest first unless `order=asc`, paged by cursor; archived ones left
    /// out unless asked.
    ///
    /// `GET /api/v2/custom-property-definitions`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`CustomPropertyDefinition`](crate::models::CustomPropertyDefinition) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<CustomPropertyDefinitionsListOptions>>,
    ) -> crate::api::PageCall<
        crate::models::CustomPropertyDefinitionList,
        crate::models::CustomPropertyDefinition,
    > {
        static WALK: crate::api::pagination::Walk<CustomPropertyDefinitionsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: CustomPropertyDefinitionsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CUSTOM_PROPERTY_DEFINITIONS_LIST,
            call,
        )
    }

    /// Create a custom property definition
    ///
    /// Plan feature.
    ///
    /// Its key is unique among the live definitions of its entity type; the key, the entity type
    /// and the type never change.
    ///
    /// `POST /api/v2/custom-property-definitions`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_custom_property_definition: crate::models::CreateCustomPropertyDefinition,
        options: impl Into<Option<CustomPropertyDefinitionsCreateOptions>>,
    ) -> crate::api::Call<crate::models::CustomPropertyDefinition> {
        let CustomPropertyDefinitionsCreateOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/custom-property-definitions")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_custom_property_definition)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a custom property definition
    ///
    /// By id; an archived one too.
    ///
    /// `GET /api/v2/custom-property-definitions/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::CustomPropertyDefinition> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/custom-property-definitions/{id}",
        )
        .with_path_param("id", id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Update a custom property definition
    ///
    /// Plan feature.
    ///
    /// A merge patch of its name, description, config, `required`, default value and display order.
    ///
    /// `PATCH /api/v2/custom-property-definitions/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn update(
        &self,
        id: &str,
        update_custom_property_definition: crate::models::UpdateCustomPropertyDefinition,
    ) -> crate::api::Call<crate::models::CustomPropertyDefinition> {
        crate::request::Request::new(
            http::Method::PATCH,
            "/api/v2/custom-property-definitions/{id}",
        )
        .with_path_param("id", id)
        .with_body_param(update_custom_property_definition)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Archive a custom property definition
    ///
    /// Plan feature.
    ///
    /// It is no longer checked on writes and its key is free for a new definition; the values
    /// resources hold under it are kept. Archiving an archived definition changes nothing.
    ///
    /// `POST /api/v2/custom-property-definitions/{id}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id: &str,
        options: impl Into<Option<CustomPropertyDefinitionsArchiveOptions>>,
    ) -> crate::api::Call<crate::models::CustomPropertyDefinition> {
        let CustomPropertyDefinitionsArchiveOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/custom-property-definitions/{id}/archive",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Restore an archived custom property definition
    ///
    /// Plan feature.
    ///
    /// Checked on writes again. Refused while another live definition of its entity type holds its
    /// key. Restoring a live definition changes nothing.
    ///
    /// `POST /api/v2/custom-property-definitions/{id}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id: &str,
        options: impl Into<Option<CustomPropertyDefinitionsUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::CustomPropertyDefinition> {
        let CustomPropertyDefinitionsUnarchiveOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/custom-property-definitions/{id}/unarchive",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
