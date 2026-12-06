// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`EntitlementsOverrides::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EntitlementsOverridesListOptions {
    /// Only the rows of this feature (code or id).
    pub feature: Option<String>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl EntitlementsOverridesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            feature: None,
            limit: None,
            after: None,
            order: None,
        }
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

/// Query and header parameters of [`EntitlementsOverrides::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EntitlementsOverridesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl EntitlementsOverridesCreateOptions {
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

/// The entitlements overrides API, from
/// [`Entitlements::overrides`](crate::api::Entitlements::overrides).
#[derive(Clone)]
pub struct EntitlementsOverrides {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for EntitlementsOverrides {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EntitlementsOverrides")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl EntitlementsOverrides {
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
        options: impl Into<Option<EntitlementsOverridesListOptions>>,
    ) -> crate::api::Call<crate::models::EntitlementOverrideList> {
        let EntitlementsOverridesListOptions {
            feature,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/entitlement-overrides",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("feature", feature)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_optional_query_param("order", order)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's overrides
    ///
    /// The open rows on the customer and on its stored resources, newest first unless `order=asc`.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/entitlement-overrides`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Entitlement`](crate::models::Entitlement) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<EntitlementsOverridesListOptions>>,
    ) -> crate::api::PageCall<crate::models::EntitlementOverrideList, crate::models::Entitlement>
    {
        static WALK: crate::api::pagination::Walk<EntitlementsOverridesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call = move |options: EntitlementsOverridesListOptions| {
            this.list_request(&id_or_external_id, options)
        };
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::ENTITLEMENTS_OVERRIDES_LIST,
            call,
        )
    }

    /// Create a customer's override
    ///
    /// A row on the customer, or with `resource` for one of its stored resources only. `effect` is
    /// `raise_to` by default: the customer gets at least this value, and a plan granting more still
    /// wins. `set` replaces what the plans give; `cap_at` limits it.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/entitlement-overrides`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        id_or_external_id: &str,
        create_entitlement_override: crate::models::CreateEntitlementOverride,
        options: impl Into<Option<EntitlementsOverridesCreateOptions>>,
    ) -> crate::api::Call<crate::models::Entitlement> {
        let EntitlementsOverridesCreateOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/entitlement-overrides",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(create_entitlement_override)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a customer's override
    ///
    /// One of the customer's open override rows, by id; a revoked one is `404`, its history kept
    /// (`GET /entitlements/{id}/history`).
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/entitlement-overrides/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
        id: &str,
    ) -> crate::api::Call<crate::models::Entitlement> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/entitlement-overrides/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Revoke a customer's override
    ///
    /// The row stops applying now; its history is kept (`GET /entitlements/{id}/history`).
    /// Revoking it again answers `204` too.
    ///
    /// `DELETE /api/v2/customers/{id_or_external_id}/entitlement-overrides/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 429, 500, 503).
    pub fn delete(&self, id_or_external_id: &str, id: &str) -> crate::api::Call<()> {
        crate::request::Request::new(
            http::Method::DELETE,
            "/api/v2/customers/{id_or_external_id}/entitlement-overrides/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_options(&self.options)
        .empty(&self.cfg)
    }

    /// Update a customer's override
    ///
    /// A merge patch: the row is revoked and its successor written under the same id, its history
    /// kept. A concurrent edit of the same row is `409`: read it again.
    ///
    /// `PATCH /api/v2/customers/{id_or_external_id}/entitlement-overrides/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        id: &str,
        update_entitlement_override: crate::models::UpdateEntitlementOverride,
    ) -> crate::api::Call<crate::models::Entitlement> {
        crate::request::Request::new(
            http::Method::PATCH,
            "/api/v2/customers/{id_or_external_id}/entitlement-overrides/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_body_param(update_entitlement_override)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
