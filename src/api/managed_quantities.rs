// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`ManagedQuantities::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ManagedQuantitiesListOptions {
    /// Archived quantities too.
    pub include_archived: Option<bool>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl ManagedQuantitiesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            include_archived: None,
            limit: None,
            after: None,
            order: None,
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

/// Query and header parameters of [`ManagedQuantities::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ManagedQuantitiesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ManagedQuantitiesCreateOptions {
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

/// Query and header parameters of [`ManagedQuantities::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ManagedQuantitiesArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ManagedQuantitiesArchiveOptions {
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

/// Query and header parameters of [`ManagedQuantities::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ManagedQuantitiesUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ManagedQuantitiesUnarchiveOptions {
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

/// The managed quantities API, from the client's
/// [`managed_quantities`](crate::api::Meteroid::managed_quantities).
#[derive(Clone)]
pub struct ManagedQuantities {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for ManagedQuantities {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ManagedQuantities")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl ManagedQuantities {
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
        options: impl Into<Option<ManagedQuantitiesListOptions>>,
    ) -> crate::api::Call<crate::models::ManagedQuantityList> {
        let ManagedQuantitiesListOptions {
            include_archived,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/managed-quantities")
            .with_optional_query_param("include_archived", include_archived)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List managed quantities
    ///
    /// The tenant's managed quantities newest first unless `order=asc`, paged by cursor. Archived ones
    /// are left out unless `include_archived`.
    ///
    /// `GET /api/v2/managed-quantities`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`ManagedQuantity`](crate::models::ManagedQuantity) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<ManagedQuantitiesListOptions>>,
    ) -> crate::api::PageCall<crate::models::ManagedQuantityList, crate::models::ManagedQuantity>
    {
        static WALK: crate::api::pagination::Walk<ManagedQuantitiesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: ManagedQuantitiesListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::MANAGED_QUANTITIES_LIST,
            call,
        )
    }

    /// Create a managed quantity
    ///
    /// A count charges can bill per unit of (seats), its code chosen: charges and subscriptions name
    /// it by it. Each subscription sets its own starting count.
    ///
    /// `POST /api/v2/managed-quantities`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_managed_quantity: crate::models::CreateManagedQuantity,
        options: impl Into<Option<ManagedQuantitiesCreateOptions>>,
    ) -> crate::api::Call<crate::models::ManagedQuantity> {
        let ManagedQuantitiesCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/managed-quantities")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_managed_quantity)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a managed quantity
    ///
    /// By id or code, archived or not.
    ///
    /// `GET /api/v2/managed-quantities/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id_or_code: &str) -> crate::api::Call<crate::models::ManagedQuantity> {
        crate::request::Request::new(http::Method::GET, "/api/v2/managed-quantities/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a managed quantity
    ///
    /// A JSON merge patch of its name and when changes take effect; the code never changes. A new
    /// `on_increase` or `on_decrease` applies to every subscription counting it, from its next
    /// change.
    ///
    /// `PATCH /api/v2/managed-quantities/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_code: &str,
        update_managed_quantity: crate::models::UpdateManagedQuantity,
    ) -> crate::api::Call<crate::models::ManagedQuantity> {
        crate::request::Request::new(
            http::Method::PATCH,
            "/api/v2/managed-quantities/{id_or_code}",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_body_param(update_managed_quantity)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Archive a managed quantity
    ///
    /// Off the catalog for new charges (a plan draft, an add-on or a subscription's own charge
    /// naming it is refused); the plans and subscriptions counting it keep billing, and a
    /// subscription's count of it can still change.
    ///
    /// `POST /api/v2/managed-quantities/{id_or_code}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<ManagedQuantitiesArchiveOptions>>,
    ) -> crate::api::Call<crate::models::ManagedQuantity> {
        let ManagedQuantitiesArchiveOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/managed-quantities/{id_or_code}/archive",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Unarchive a managed quantity
    ///
    /// New charges may count it again. Unarchiving a live quantity changes nothing.
    ///
    /// `POST /api/v2/managed-quantities/{id_or_code}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<ManagedQuantitiesUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::ManagedQuantity> {
        let ManagedQuantitiesUnarchiveOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/managed-quantities/{id_or_code}/unarchive",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
