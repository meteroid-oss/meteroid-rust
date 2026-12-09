// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Invoices::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct InvoicesListOptions {
    /// Only this customer's: its id or external id.
    pub customer: Option<String>,
    /// Only this subscription's, by id or external id; with the consolidated invoices its drafts
    /// were merged into.
    pub subscription: Option<String>,
    /// Only those in one of these statuses: repeat the parameter for several
    /// (`?status=draft&status=finalized`).
    pub status: Option<Vec<InvoiceStatus>>,
    /// Only those in one of these payment statuses; repeat the parameter for several.
    pub payment_status: Option<Vec<PaymentStatus>>,
    /// ISO 4217, like `EUR`.
    pub currency: Option<String>,
    /// Only those finalized after this moment (RFC 3339).
    pub issued_after: Option<chrono::DateTime<chrono::Utc>>,
    /// Only those whose `updated_at` is after this moment (RFC 3339): created or changed since,
    /// a draft's every edit included. A change can commit under a time earlier than one already
    /// read: ask from the latest `updated_at` read minus 5 minutes, and skip what reads again
    /// unchanged.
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

impl InvoicesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
            subscription: None,
            status: None,
            payment_status: None,
            currency: None,
            issued_after: None,
            updated_after: None,
            created_after: None,
            created_before: None,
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
    pub fn status(mut self, status: impl Into<Vec<InvoiceStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<InvoiceStatus>>) -> Self {
        self.status = status;
        self
    }

    /// Sets the `payment_status` query parameter.
    #[must_use]
    pub fn payment_status(mut self, payment_status: impl Into<Vec<PaymentStatus>>) -> Self {
        self.payment_status = Some(payment_status.into());
        self
    }

    /// Sets the `payment_status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_payment_status(mut self, payment_status: Option<Vec<PaymentStatus>>) -> Self {
        self.payment_status = payment_status;
        self
    }

    /// Sets the `currency` query parameter.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Sets the `currency` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_currency(mut self, currency: Option<String>) -> Self {
        self.currency = currency;
        self
    }

    /// Sets the `issued_after` query parameter.
    #[must_use]
    pub fn issued_after(mut self, issued_after: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.issued_after = Some(issued_after.into());
        self
    }

    /// Sets the `issued_after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_issued_after(
        mut self,
        issued_after: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.issued_after = issued_after;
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

/// Query and header parameters of [`Invoices::create`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct InvoicesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl InvoicesCreateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`Invoices::finalize`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct InvoicesFinalizeOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl InvoicesFinalizeOptions {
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

/// Query and header parameters of [`Invoices::mark_paid`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct InvoicesMarkPaidOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl InvoicesMarkPaidOptions {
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

/// Query and header parameters of [`Invoices::mark_uncollectible`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct InvoicesMarkUncollectibleOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl InvoicesMarkUncollectibleOptions {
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

/// Query and header parameters of [`Invoices::refresh`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct InvoicesRefreshOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl InvoicesRefreshOptions {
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

/// Query and header parameters of [`Invoices::void`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct InvoicesVoidOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl InvoicesVoidOptions {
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

/// The invoices API, from the client's
/// [`invoices`](crate::api::Meteroid::invoices).
#[derive(Clone)]
pub struct Invoices {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Invoices {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Invoices")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Invoices {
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

    /// The payments API, with the options of this one.
    #[must_use]
    pub fn payments(&self) -> super::InvoicesPayments {
        super::InvoicesPayments::new(self.cfg.clone()).with_options(self.options.clone())
    }

    fn list_request(
        &self,
        options: impl Into<Option<InvoicesListOptions>>,
    ) -> crate::api::Call<crate::models::InvoiceList> {
        let InvoicesListOptions {
            customer,
            subscription,
            status,
            payment_status,
            currency,
            issued_after,
            updated_after,
            created_after,
            created_before,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/invoices")
            .with_optional_query_param("customer", customer)
            .with_optional_query_param("subscription", subscription)
            .with_optional_exploded_query_param("status", status)
            .with_optional_exploded_query_param("payment_status", payment_status)
            .with_optional_query_param("currency", currency)
            .with_optional_query_param("issued_after", issued_after)
            .with_optional_query_param("updated_after", updated_after)
            .with_optional_query_param("created_after", created_after)
            .with_optional_query_param("created_before", created_before)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List invoices
    ///
    /// The tenant's invoices, newest first unless `order=asc`, paged by cursor, without what is read
    /// on a single one (lines, payments, credit notes). An invoice merged into a consolidated one is listed under
    /// its subscription only.
    ///
    /// `GET /api/v2/invoices`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Invoice`](crate::models::Invoice) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<InvoicesListOptions>>,
    ) -> crate::api::PageCall<crate::models::InvoiceList, crate::models::Invoice> {
        static WALK: crate::api::pagination::Walk<InvoicesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: InvoicesListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::INVOICES_LIST,
            call,
        )
    }

    /// Create a one-off invoice
    ///
    /// An invoice written by hand to a customer, beside any subscription: its lines priced as
    /// `quantity × unit_price`, each taxed at its `tax_rate`, totalled by the store as the dashboard's
    /// editor prices them. A draft unless `status: finalized`, which issues it at once. An
    /// `Idempotency-Key` is required: a retry never bills twice.
    ///
    /// `POST /api/v2/invoices`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_invoice: crate::models::CreateInvoice,
        options: InvoicesCreateOptions,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesCreateOptions { idempotency_key } = options;

        crate::request::Request::new(http::Method::POST, "/api/v2/invoices")
            .with_header_param("Idempotency-Key", &idempotency_key)
            .with_body_param(create_invoice)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get an invoice
    ///
    /// With its lines as they were billed (tiers, packages, dimension rates and levels as
    /// sublines), its taxes, coupons, payments and credit notes. A draft reads as it would be issued
    /// today.
    ///
    /// `GET /api/v2/invoices/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::Invoice> {
        crate::request::Request::new(http::Method::GET, "/api/v2/invoices/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update an invoice
    ///
    /// A JSON merge patch. Custom properties change at any status, `auto_collection` on a draft or
    /// an unpaid issued invoice. On a draft, the lines, memo, purchase order and due date change too:
    /// `lines` is the whole list, kept lines named by `id`, each priced as `quantity × unit_price`.
    /// The draft then finalizes from these lines, no longer from usage. Refused while a payment of
    /// the draft is in progress, and on a draft billing usage in credits.
    ///
    /// `PATCH /api/v2/invoices/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id: &str,
        update_invoice: crate::models::UpdateInvoice,
    ) -> crate::api::Call<crate::models::Invoice> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/invoices/{id}")
            .with_path_param("id", id)
            .with_body_param(update_invoice)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Finalize a draft
    ///
    /// Issues it now: priced a last time, numbered, dated, then sent and collected as its
    /// subscription or customer says. Its PDF follows shortly (`files.pdf`).
    ///
    /// `POST /api/v2/invoices/{id}/finalize`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn finalize(
        &self,
        id: &str,
        options: impl Into<Option<InvoicesFinalizeOptions>>,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesFinalizeOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/invoices/{id}/finalize")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Mark an invoice paid
    ///
    /// Records the whole amount due as received outside Meteroid (a transfer, a check): the invoice
    /// is paid, a written-off one `finalized` again. A part of it is recorded with `POST …/payments`.
    ///
    /// `POST /api/v2/invoices/{id}/mark-paid`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn mark_paid(
        &self,
        id: &str,
        mark_paid: crate::models::MarkPaid,
        options: impl Into<Option<InvoicesMarkPaidOptions>>,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesMarkPaidOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/invoices/{id}/mark-paid")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(mark_paid)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Mark an invoice uncollectible
    ///
    /// Writes off an issued invoice and stops its reminders. Marking it again changes nothing.
    ///
    /// `POST /api/v2/invoices/{id}/mark-uncollectible`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn mark_uncollectible(
        &self,
        id: &str,
        options: impl Into<Option<InvoicesMarkUncollectibleOptions>>,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesMarkUncollectibleOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/invoices/{id}/mark-uncollectible",
        )
        .with_path_param("id", id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Issue a payment link
    ///
    /// The hosted page where the customer pays an issued, unpaid invoice, as in its email and PDF.
    /// Refused for a draft, void or written-off invoice (`invoice_not_finalized`), and for one
    /// paid, carried forward or consolidated (`conflict`). Safe to retry: it returns the same link
    /// while it lasts.
    ///
    /// `POST /api/v2/invoices/{id}/payment-link`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 429, 500, 503).
    pub fn create_payment_link(
        &self,
        id: &str,
    ) -> crate::api::Call<crate::models::InvoicePaymentLink> {
        crate::request::Request::new(http::Method::POST, "/api/v2/invoices/{id}/payment-link")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Download an invoice's PDF
    ///
    /// `404` until it is generated, shortly after the invoice is issued: see `files.pdf`.
    ///
    /// `GET /api/v2/invoices/{id}/pdf`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn download_pdf(&self, id: &str) -> crate::api::Call<crate::api::BinaryResponse> {
        crate::request::Request::new(http::Method::GET, "/api/v2/invoices/{id}/pdf")
            .with_path_param("id", id)
            .with_options(&self.options)
            .binary(&self.cfg)
    }

    /// Refresh a draft
    ///
    /// Prices the draft again against the usage, credits, coupons and tax as they are now (drafts are
    /// also refreshed in the background; this forces it, after late events for instance). A one-off
    /// draft keeps its lines as written: its customer details (unless overridden), its tax (by the
    /// customer's tax status) and its totals are computed again. Refused while a payment of it is in
    /// progress, or once it is merged into a consolidated invoice.
    ///
    /// `POST /api/v2/invoices/{id}/refresh`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn refresh(
        &self,
        id: &str,
        options: impl Into<Option<InvoicesRefreshOptions>>,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesRefreshOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/invoices/{id}/refresh")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Void an invoice
    ///
    /// Cancels an issued invoice: nothing more is collected on it, and what it billed is given back
    /// as the store voids it (credit it granted lapses).
    ///
    /// `POST /api/v2/invoices/{id}/void`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn void(
        &self,
        id: &str,
        options: impl Into<Option<InvoicesVoidOptions>>,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesVoidOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/invoices/{id}/void")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Download an invoice's e-invoice
    ///
    /// The structured e-invoice (EN 16931 XML) issued with it; for Factur-X, the same XML is in the
    /// PDF. `404` when e-invoicing is off or the invoice could not be issued as one: see
    /// `einvoicing_status`.
    ///
    /// `GET /api/v2/invoices/{id}/xml`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn download_xml(&self, id: &str) -> crate::api::Call<crate::api::BinaryResponse> {
        crate::request::Request::new(http::Method::GET, "/api/v2/invoices/{id}/xml")
            .with_path_param("id", id)
            .with_options(&self.options)
            .binary(&self.cfg)
    }
}
