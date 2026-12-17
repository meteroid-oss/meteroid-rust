// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Licenses::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct LicensesListOptions {
    /// Only the customer's, by id or external id.
    pub customer: Option<String>,
    /// Only those tied to this subscription, by id or external id.
    pub subscription: Option<String>,
    /// Only the licenses in one of these statuses (repeat the parameter for several); every
    /// license but the revoked ones when left out.
    pub status: Option<Vec<LicenseStatus>>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl LicensesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
            subscription: None,
            status: None,
            limit: None,
            after: None,
            order: None,
        }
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

    /// Sets the `subscription` query parameter.
    #[must_use]
    pub fn subscription(mut self, subscription: impl Into<String>) -> Self {
        self.subscription = Some(subscription.into());
        self
    }

    /// Sets the `subscription` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_subscription(mut self, subscription: Option<String>) -> Self {
        self.subscription = subscription;
        self
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<LicenseStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<LicenseStatus>>) -> Self {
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

/// Query and header parameters of [`Licenses::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct LicensesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl LicensesCreateOptions {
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

/// Query and header parameters of [`Licenses::revoke`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct LicensesRevokeOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl LicensesRevokeOptions {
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

/// Query and header parameters of [`Licenses::sign_offline`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct LicensesSignOfflineOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl LicensesSignOfflineOptions {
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

/// The licenses API, from the client's
/// [`licenses`](crate::api::Meteroid::licenses).
#[derive(Clone)]
pub struct Licenses {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Licenses {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Licenses")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Licenses {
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
        options: impl Into<Option<LicensesListOptions>>,
    ) -> crate::api::Call<crate::models::LicenseList> {
        let LicensesListOptions {
            customer,
            subscription,
            status,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/licenses")
            .with_optional_query_param("customer", customer)
            .with_optional_query_param("subscription", subscription)
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List licenses
    ///
    /// Plan feature.
    ///
    /// Newest first unless `order=asc`, paged in SQL. Revoked licenses are left out unless asked.
    ///
    /// `GET /api/v2/licenses`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`License`](crate::models::License) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<LicensesListOptions>>,
    ) -> crate::api::PageCall<crate::models::LicenseList, crate::models::License> {
        static WALK: crate::api::pagination::Walk<LicensesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: LicensesListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::LICENSES_LIST,
            call,
        )
    }

    /// Issue a license
    ///
    /// Plan feature.
    ///
    /// To a customer, tied to one of its subscriptions or not. Online, it is pending until the
    /// installation activates it with the answered code; offline, it is answered signed; ephemeral,
    /// its reusable code is answered. The code or the signed license is answered this once: a retry
    /// under the same `Idempotency-Key` issues no other license and answers neither.
    ///
    /// `POST /api/v2/licenses`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_license: crate::models::CreateLicense,
        options: impl Into<Option<LicensesCreateOptions>>,
    ) -> crate::api::Call<crate::models::IssuedLicenseResponse> {
        let LicensesCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/licenses")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_license)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a license
    ///
    /// Plan feature.
    ///
    /// By id, revoked ones included, without its activation code: read it with `GET
    /// …/activation-code`.
    ///
    /// `GET /api/v2/licenses/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::License> {
        crate::request::Request::new(http::Method::GET, "/api/v2/licenses/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a license's activation code
    ///
    /// Plan feature.
    ///
    /// Until the license is activated or revoked; an ephemeral license's, until it is revoked.
    ///
    /// `GET /api/v2/licenses/{id}/activation-code`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve_activation_code(
        &self,
        id: &str,
    ) -> crate::api::Call<crate::models::ActivationCode> {
        crate::request::Request::new(http::Method::GET, "/api/v2/licenses/{id}/activation-code")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Revoke a license
    ///
    /// Plan feature.
    ///
    /// It is not renewed again; with `immediately`, the installation drops it on its next refresh.
    /// Revoking a revoked license changes nothing, but to stop at once one left to run out. The body
    /// is optional.
    ///
    /// `POST /api/v2/licenses/{id}/revoke`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn revoke(
        &self,
        id: &str,
        revoke_license: crate::models::RevokeLicense,
        options: impl Into<Option<LicensesRevokeOptions>>,
    ) -> crate::api::Call<crate::models::License> {
        let LicensesRevokeOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/licenses/{id}/revoke")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(revoke_license)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Sign an offline license
    ///
    /// Plan feature.
    ///
    /// A long-lived license for an air-gapped installation, signed from an existing license (to
    /// renew an offline license before it expires, say). Given an installation id, the license is
    /// bound to it; a license bound already is signed for its installation only. Answered this
    /// once: a retry under the same `Idempotency-Key` answers no signed license; sign another.
    ///
    /// `POST /api/v2/licenses/{id}/sign-offline`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn sign_offline(
        &self,
        id: &str,
        sign_offline_license: crate::models::SignOfflineLicense,
        options: impl Into<Option<LicensesSignOfflineOptions>>,
    ) -> crate::api::Call<crate::models::OfflineLicense> {
        let LicensesSignOfflineOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/licenses/{id}/sign-offline")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(sign_offline_license)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get the licensing signing keys
    ///
    /// Plan feature.
    ///
    /// The keys licenses are signed with, and the public endpoints installations talk to.
    ///
    /// `GET /api/v2/licensing/signing-keys`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 429, 500, 503).
    pub fn list_signing_keys(&self) -> crate::api::Call<crate::models::SigningKeys> {
        crate::request::Request::new(http::Method::GET, "/api/v2/licensing/signing-keys")
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
