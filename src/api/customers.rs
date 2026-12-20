// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Customers::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomersListOptions {
    /// Matched anywhere in the name, the external id or the email, ignoring case.
    pub search: Option<String>,
    /// The archived customers too; `false` by default.
    pub include_archived: Option<bool>,
    /// Only those changed after this moment (RFC 3339), to sync changes since a last read. A
    /// change can commit under a time earlier than one already read: ask from the latest
    /// `updated_at` read minus 5 minutes, and skip what reads again unchanged.
    pub updated_after: Option<chrono::DateTime<chrono::Utc>>,
    /// Only those created after this moment (RFC 3339).
    pub created_after: Option<chrono::DateTime<chrono::Utc>>,
    /// Only those created before this moment (RFC 3339).
    pub created_before: Option<chrono::DateTime<chrono::Utc>>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl CustomersListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            search: None,
            include_archived: None,
            updated_after: None,
            created_after: None,
            created_before: None,
            limit: None,
            after: None,
            order: None,
        }
    }

    /// Sets the `search` query parameter.
    #[must_use]
    pub fn search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }

    /// Sets the `search` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_search(mut self, search: Option<String>) -> Self {
        self.search = search;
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

    /// Sets the `updated_after` query parameter.
    #[must_use]
    pub fn updated_after(
        mut self,
        updated_after: impl Into<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.updated_after = Some(updated_after.into());
        self
    }

    /// Sets the `updated_after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_updated_after(
        mut self,
        updated_after: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.updated_after = updated_after;
        self
    }

    /// Sets the `created_after` query parameter.
    #[must_use]
    pub fn created_after(
        mut self,
        created_after: impl Into<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_after = Some(created_after.into());
        self
    }

    /// Sets the `created_after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_created_after(
        mut self,
        created_after: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_after = created_after;
        self
    }

    /// Sets the `created_before` query parameter.
    #[must_use]
    pub fn created_before(
        mut self,
        created_before: impl Into<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_before = Some(created_before.into());
        self
    }

    /// Sets the `created_before` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_created_before(
        mut self,
        created_before: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.created_before = created_before;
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

/// Query and header parameters of [`Customers::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomersCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomersCreateOptions {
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

/// Query and header parameters of [`Customers::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomersArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomersArchiveOptions {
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

/// Query and header parameters of [`Customers::create_payment_method_setup`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomersCreatePaymentMethodSetupOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomersCreatePaymentMethodSetupOptions {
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

/// Query and header parameters of [`Customers::create_portal_token`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomersCreatePortalTokenOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomersCreatePortalTokenOptions {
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

/// Query and header parameters of [`Customers::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomersUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CustomersUnarchiveOptions {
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

/// The customers API, from the client's
/// [`customers`](crate::api::Meteroid::customers).
#[derive(Clone)]
pub struct Customers {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Customers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Customers")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Customers {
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

    /// The payment methods API, with the options of this one.
    #[must_use]
    pub fn payment_methods(&self) -> super::CustomersPaymentMethods {
        super::CustomersPaymentMethods::new(self.cfg.clone()).with_options(self.options.clone())
    }

    fn list_request(
        &self,
        options: impl Into<Option<CustomersListOptions>>,
    ) -> crate::api::Call<crate::models::CustomerList> {
        let CustomersListOptions {
            search,
            include_archived,
            updated_after,
            created_after,
            created_before,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/customers")
            .with_optional_query_param("search", search)
            .with_optional_query_param("include_archived", include_archived)
            .with_optional_query_param("updated_after", updated_after)
            .with_optional_query_param("created_after", created_after)
            .with_optional_query_param("created_before", created_before)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List customers
    ///
    /// The tenant's live customers, newest first unless `order=asc`, paged by cursor; the archived
    /// ones too with `include_archived=true`.
    ///
    /// `GET /api/v2/customers`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Customer`](crate::models::Customer) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<CustomersListOptions>>,
    ) -> crate::api::PageCall<crate::models::CustomerList, crate::models::Customer> {
        static WALK: crate::api::pagination::Walk<CustomersListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: CustomersListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CUSTOMERS_LIST,
            call,
        )
    }

    /// Create a customer
    ///
    /// Answers the customer created. A company needs a `name`; an individual a `first_name`, a
    /// `last_name` and a billing country, its `name` made of them. `currency` is one of the
    /// tenant's, else set by the customer's first subscription, invoice or wallet credit, and fixed
    /// once it has one of them; the invoicing entity is the tenant's default unless `invoicing.entity` names
    /// another. An `external_id` another customer has is refused (`409 code_taken` at `/external_id`).
    /// With `signup`, the customer is subscribed to a product family's sign-up plan in the same
    /// transaction: a plan that cannot sign it up refuses the customer too (`422` under `/signup`).
    ///
    /// `POST /api/v2/customers`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_customer: crate::models::CreateCustomer,
        options: impl Into<Option<CustomersCreateOptions>>,
    ) -> crate::api::Call<crate::models::Customer> {
        let CustomersCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/customers")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_customer)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a customer
    ///
    /// By id or external id; an archived one too.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id_or_external_id: &str) -> crate::api::Call<crate::models::Customer> {
        crate::request::Request::new(http::Method::GET, "/api/v2/customers/{id_or_external_id}")
            .with_path_param("id_or_external_id", id_or_external_id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a customer
    ///
    /// A JSON merge patch of the customer as written (`POST /customers`): a field left out is
    /// unchanged, `null` clears it, an object (an address, `tax`, `invoicing`,
    /// `custom_properties`) is merged field by field and a list is replaced.
    ///
    /// `PATCH /api/v2/customers/{id_or_external_id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        update_customer: crate::models::UpdateCustomer,
    ) -> crate::api::Call<crate::models::Customer> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/customers/{id_or_external_id}")
            .with_path_param("id_or_external_id", id_or_external_id)
            .with_body_param(update_customer)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a customer
    ///
    /// Nothing linked to it is deleted. A customer with a subscription that is active, in trial or
    /// waiting for its activation is refused: cancel them first.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CustomersArchiveOptions>>,
    ) -> crate::api::Call<crate::models::Customer> {
        let CustomersArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/archive",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's payment method options
    ///
    /// The payment methods the customer may set up with `POST …/payment-method-setups`, per the
    /// providers of their invoicing entity.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/payment-method-options`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn list_payment_method_options(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::PaymentMethodOptionList> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/payment-method-options",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Start a payment method set-up
    ///
    /// The page to send the customer's browser to, to add a card or a direct debit mandate from your
    /// own UI. They come back to `return_url`.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/payment-method-setups`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create_payment_method_setup(
        &self,
        id_or_external_id: &str,
        payment_method_setup_input: crate::models::PaymentMethodSetupInput,
        options: impl Into<Option<CustomersCreatePaymentMethodSetupOptions>>,
    ) -> crate::api::Call<crate::models::PaymentMethodSetup> {
        let CustomersCreatePaymentMethodSetupOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/payment-method-setups",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(payment_method_setup_input)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Issue a portal token
    ///
    /// A token opening the customer portal, or reading the customer's billing state from a browser
    /// with the read scope. The body may be left out: a day, every scope.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/portal-token`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create_portal_token(
        &self,
        id_or_external_id: &str,
        create_portal_token: crate::models::CreatePortalToken,
        options: impl Into<Option<CustomersCreatePortalTokenOptions>>,
    ) -> crate::api::Call<crate::models::PortalToken> {
        let CustomersCreatePortalTokenOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/portal-token",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(create_portal_token)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Restore an archived customer
    ///
    /// Brings the customer back into lists and new uses, and answers it. Restoring a live customer
    /// changes nothing.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CustomersUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::Customer> {
        let CustomersUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/unarchive",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
