// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CreditNotes::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreditNotesListOptions {
    /// Only this customer's: its id or external id.
    pub customer: Option<String>,
    /// Only those crediting this invoice, by id.
    pub invoice: Option<String>,
    /// Only this subscription's, by id or external id.
    pub subscription: Option<String>,
    /// Only those in one of these statuses: repeat the parameter for several
    /// (`?status=draft&status=finalized`).
    pub status: Option<Vec<CreditNoteStatus>>,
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

impl CreditNotesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
            invoice: None,
            subscription: None,
            status: None,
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

    /// Sets the `invoice` query parameter.
    #[must_use]
    pub fn invoice(mut self, invoice: impl Into<String>) -> Self {
        self.invoice = Some(invoice.into());
        self
    }

    /// Sets the `invoice` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_invoice(mut self, invoice: Option<String>) -> Self {
        self.invoice = invoice;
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
    pub fn status(mut self, status: impl Into<Vec<CreditNoteStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<CreditNoteStatus>>) -> Self {
        self.status = status;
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

/// Query and header parameters of [`CreditNotes::create`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct CreditNotesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl CreditNotesCreateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`CreditNotes::finalize`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreditNotesFinalizeOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CreditNotesFinalizeOptions {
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

/// Query and header parameters of [`CreditNotes::void`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreditNotesVoidOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl CreditNotesVoidOptions {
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

/// The credit notes API, from the client's
/// [`credit_notes`](crate::api::Meteroid::credit_notes).
#[derive(Clone)]
pub struct CreditNotes {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CreditNotes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreditNotes")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CreditNotes {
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
        options: impl Into<Option<CreditNotesListOptions>>,
    ) -> crate::api::Call<crate::models::CreditNoteList> {
        let CreditNotesListOptions {
            customer,
            invoice,
            subscription,
            status,
            created_after,
            created_before,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/credit-notes")
            .with_optional_query_param("customer", customer)
            .with_optional_query_param("invoice", invoice)
            .with_optional_query_param("subscription", subscription)
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("created_after", created_after)
            .with_optional_query_param("created_before", created_before)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List credit notes
    ///
    /// The tenant's credit notes, newest first unless `order=asc`, paged by cursor, without their
    /// lines.
    ///
    /// `GET /api/v2/credit-notes`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`CreditNote`](crate::models::CreditNote) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<CreditNotesListOptions>>,
    ) -> crate::api::PageCall<crate::models::CreditNoteList, crate::models::CreditNote> {
        static WALK: crate::api::pagination::Walk<CreditNotesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: CreditNotesListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CREDIT_NOTES_LIST,
            call,
        )
    }

    /// Issue a credit note
    ///
    /// Credits a finalized invoice, by line (`lines`, each by its id on the invoice) or in full, as
    /// the dashboard does: the credit goes back as `type` says (to the customer's
    /// balance, refunded, or the invoice's debt cancelled), its tax reversed as it was charged.
    /// Finalized at once unless `status: draft`. A refund note gives its money back as it is issued
    /// when `refund` says how: through the payment provider, or recorded as refunded outside
    /// Meteroid; its `refund_status` follows. An `Idempotency-Key` is required: a retry never
    /// credits twice.
    ///
    /// `POST /api/v2/credit-notes`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        issue_credit_note: crate::models::IssueCreditNote,
        options: CreditNotesCreateOptions,
    ) -> crate::api::Call<crate::models::CreditNote> {
        let CreditNotesCreateOptions { idempotency_key } = options;

        crate::request::Request::new(http::Method::POST, "/api/v2/credit-notes")
            .with_header_param("Idempotency-Key", &idempotency_key)
            .with_body_param(issue_credit_note)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a credit note
    ///
    /// With its lines, rendered as an invoice's.
    ///
    /// `GET /api/v2/credit-notes/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::CreditNote> {
        crate::request::Request::new(http::Method::GET, "/api/v2/credit-notes/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a credit note
    ///
    /// A JSON merge patch of its custom properties.
    ///
    /// `PATCH /api/v2/credit-notes/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn update(
        &self,
        id: &str,
        update_credit_note: crate::models::UpdateCreditNote,
    ) -> crate::api::Call<crate::models::CreditNote> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/credit-notes/{id}")
            .with_path_param("id", id)
            .with_body_param(update_credit_note)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Finalize a draft credit note
    ///
    /// Issues it now: numbered and dated, its credit applied as its `type` says (to the customer's
    /// balance, refunded, or the invoice's debt cancelled), as the dashboard issues a draft.
    ///
    /// `POST /api/v2/credit-notes/{id}/finalize`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn finalize(
        &self,
        id: &str,
        options: impl Into<Option<CreditNotesFinalizeOptions>>,
    ) -> crate::api::Call<crate::models::CreditNote> {
        let CreditNotesFinalizeOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/credit-notes/{id}/finalize")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Download a credit note's PDF
    ///
    /// `404` until it is generated, shortly after the note is finalized: see `files.pdf`.
    ///
    /// `GET /api/v2/credit-notes/{id}/pdf`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn download_pdf(&self, id: &str) -> crate::api::Call<crate::api::BinaryResponse> {
        crate::request::Request::new(http::Method::GET, "/api/v2/credit-notes/{id}/pdf")
            .with_path_param("id", id)
            .with_options(&self.options)
            .binary(&self.cfg)
    }

    /// Void a credit note
    ///
    /// Cancels a finalized credit note: the credit it returned to the customer's balance is taken
    /// back and its invoice owes again what the note credited. A `credit_note.voided` webhook follows.
    /// Refused for the note of a voided invoice, and for one whose money was refunded or whose
    /// cancelled debt was carried to a later invoice.
    ///
    /// `POST /api/v2/credit-notes/{id}/void`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn void(
        &self,
        id: &str,
        options: impl Into<Option<CreditNotesVoidOptions>>,
    ) -> crate::api::Call<crate::models::CreditNote> {
        let CreditNotesVoidOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/credit-notes/{id}/void")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Download a credit note's e-invoice
    ///
    /// The structured e-invoice (EN 16931 XML) issued with it. `404` when it was not issued as one.
    ///
    /// `GET /api/v2/credit-notes/{id}/xml`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn download_xml(&self, id: &str) -> crate::api::Call<crate::api::BinaryResponse> {
        crate::request::Request::new(http::Method::GET, "/api/v2/credit-notes/{id}/xml")
            .with_path_param("id", id)
            .with_options(&self.options)
            .binary(&self.cfg)
    }
}
