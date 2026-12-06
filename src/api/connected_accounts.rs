// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`ConnectedAccounts::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ConnectedAccountsListOptions {
    /// Only the accounts in one of these statuses: repeat the parameter for several
    /// (`?status=pending&status=active`).
    pub status: Option<Vec<ConnectionStatus>>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl ConnectedAccountsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            status: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<ConnectionStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<ConnectionStatus>>) -> Self {
        self.status = status;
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

/// Query and header parameters of [`ConnectedAccounts::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ConnectedAccountsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ConnectedAccountsCreateOptions {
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

/// Query and header parameters of [`ConnectedAccounts::create_onboarding_link`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ConnectedAccountsCreateOnboardingLinkOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl ConnectedAccountsCreateOnboardingLinkOptions {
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

/// The connected accounts API, from the client's
/// [`connected_accounts`](crate::api::Meteroid::connected_accounts).
#[derive(Clone)]
pub struct ConnectedAccounts {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for ConnectedAccounts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConnectedAccounts")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl ConnectedAccounts {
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
        options: impl Into<Option<ConnectedAccountsListOptions>>,
    ) -> crate::api::Call<crate::models::ConnectedAccountList> {
        let ConnectedAccountsListOptions {
            status,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/connected-accounts")
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List connected accounts
    ///
    /// Plan feature.
    ///
    /// The platform's accounts newest first unless `order=asc`, paged in SQL.
    ///
    /// `GET /api/v2/connected-accounts`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`ConnectedAccount`](crate::models::ConnectedAccount) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<ConnectedAccountsListOptions>>,
    ) -> crate::api::PageCall<crate::models::ConnectedAccountList, crate::models::ConnectedAccount>
    {
        static WALK: crate::api::pagination::Walk<ConnectedAccountsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: ConnectedAccountsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CONNECTED_ACCOUNTS_LIST,
            call,
        )
    }

    /// Create a connected account
    ///
    /// Plan feature.
    ///
    /// A pending express account and the link its owner onboards with, which creates its
    /// organization. The link is a credential: a retry under the same `Idempotency-Key` creates no
    /// other account and does not answer the link again; make a new one with `POST …/onboarding-links`.
    ///
    /// `POST /api/v2/connected-accounts`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_connected_account: crate::models::CreateConnectedAccount,
        options: impl Into<Option<ConnectedAccountsCreateOptions>>,
    ) -> crate::api::Call<crate::models::CreatedConnectedAccount> {
        let ConnectedAccountsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/connected-accounts")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_connected_account)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a connected account
    ///
    /// Plan feature.
    ///
    /// One of the platform's accounts, by id, revoked ones included.
    ///
    /// `GET /api/v2/connected-accounts/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::ConnectedAccount> {
        crate::request::Request::new(http::Method::GET, "/api/v2/connected-accounts/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Disconnect a connected account
    ///
    /// Plan feature.
    ///
    /// The account is revoked and every token issued for its organization stops working; it still
    /// reads, `revoked`. Disconnecting a revoked account answers `204` again.
    ///
    /// `DELETE /api/v2/connected-accounts/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn disconnect(&self, id: &str) -> crate::api::Call<()> {
        crate::request::Request::new(http::Method::DELETE, "/api/v2/connected-accounts/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .empty(&self.cfg)
    }

    /// Create an onboarding link
    ///
    /// Plan feature.
    ///
    /// A new link for the account's owner; any unused one stops working. The body is optional.
    ///
    /// `POST /api/v2/connected-accounts/{id}/onboarding-links`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create_onboarding_link(
        &self,
        id: &str,
        create_onboarding_link: crate::models::CreateOnboardingLink,
        options: impl Into<Option<ConnectedAccountsCreateOnboardingLinkOptions>>,
    ) -> crate::api::Call<crate::models::OnboardingLink> {
        let ConnectedAccountsCreateOnboardingLinkOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/connected-accounts/{id}/onboarding-links",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(create_onboarding_link)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
