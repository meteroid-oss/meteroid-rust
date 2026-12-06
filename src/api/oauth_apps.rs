// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`OauthApps::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct OauthAppsListOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first. Send the same one with each
    /// page's cursor.
    pub order: Option<Order>,
}

impl OauthAppsListOptions {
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

/// Query and header parameters of [`OauthApps::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct OauthAppsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl OauthAppsCreateOptions {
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

/// Query and header parameters of [`OauthApps::rotate_secret`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct OauthAppsRotateSecretOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl OauthAppsRotateSecretOptions {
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

/// The oauth apps API, from the client's
/// [`oauth_apps`](crate::api::Meteroid::oauth_apps).
#[derive(Clone)]
pub struct OauthApps {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for OauthApps {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OauthApps")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl OauthApps {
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
        options: impl Into<Option<OauthAppsListOptions>>,
    ) -> crate::api::Call<crate::models::OAuthAppList> {
        let OauthAppsListOptions {
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/oauth-apps")
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List OAuth apps
    ///
    /// Plan feature.
    ///
    /// The platform's apps, newest first unless `order=asc`.
    ///
    /// `GET /api/v2/oauth-apps`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`OAuthApp`](crate::models::OAuthApp) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<OauthAppsListOptions>>,
    ) -> crate::api::PageCall<crate::models::OAuthAppList, crate::models::OAuthApp> {
        static WALK: crate::api::pagination::Walk<OauthAppsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: OauthAppsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::OAUTH_APPS_LIST,
            call,
        )
    }

    /// Create an OAuth app
    ///
    /// Plan feature.
    ///
    /// Answers the app with its client secret, shown this once. A retry under the same
    /// `Idempotency-Key` creates no other app and does not answer the secret again: rotate it.
    ///
    /// `POST /api/v2/oauth-apps`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_o_auth_app: crate::models::CreateOAuthApp,
        options: impl Into<Option<OauthAppsCreateOptions>>,
    ) -> crate::api::Call<crate::models::CreatedOAuthApp> {
        let OauthAppsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/oauth-apps")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_o_auth_app)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get an OAuth app
    ///
    /// Plan feature.
    ///
    /// One of the platform's apps, by id, without its client secret (only its hint).
    ///
    /// `GET /api/v2/oauth-apps/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::OAuthApp> {
        crate::request::Request::new(http::Method::GET, "/api/v2/oauth-apps/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Delete an OAuth app
    ///
    /// Plan feature.
    ///
    /// The tokens issued to it stop working.
    ///
    /// `DELETE /api/v2/oauth-apps/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn delete(&self, id: &str) -> crate::api::Call<()> {
        crate::request::Request::new(http::Method::DELETE, "/api/v2/oauth-apps/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .empty(&self.cfg)
    }

    /// Rotate an OAuth app's client secret
    ///
    /// Plan feature.
    ///
    /// The previous secret stops working at once. Answered this once: a retry under the same
    /// `Idempotency-Key` rotates nothing and does not answer the secret again.
    ///
    /// `POST /api/v2/oauth-apps/{id}/rotate-secret`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn rotate_secret(
        &self,
        id: &str,
        options: impl Into<Option<OauthAppsRotateSecretOptions>>,
    ) -> crate::api::Call<crate::models::OAuthAppSecret> {
        let OauthAppsRotateSecretOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/oauth-apps/{id}/rotate-secret")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
