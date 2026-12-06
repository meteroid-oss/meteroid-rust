// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Quotes::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuotesListOptions {
    /// Only this customer's: its id or its external id.
    pub customer: Option<String>,
    /// Only those in one of these statuses: repeat the parameter for several
    /// (`?status=draft&status=pending`).
    pub status: Option<Vec<QuoteStatus>>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl QuotesListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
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

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<QuoteStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<QuoteStatus>>) -> Self {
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

/// Query and header parameters of [`Quotes::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuotesCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl QuotesCreateOptions {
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

/// Query and header parameters of [`Quotes::accept`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuotesAcceptOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl QuotesAcceptOptions {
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

/// Query and header parameters of [`Quotes::cancel`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuotesCancelOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl QuotesCancelOptions {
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

/// Query and header parameters of [`Quotes::convert`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuotesConvertOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl QuotesConvertOptions {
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

/// Query and header parameters of [`Quotes::duplicate`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuotesDuplicateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl QuotesDuplicateOptions {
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

/// Query and header parameters of [`Quotes::send`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct QuotesSendOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl QuotesSendOptions {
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

/// The quotes API, from the client's
/// [`quotes`](crate::api::Meteroid::quotes).
#[derive(Clone)]
pub struct Quotes {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Quotes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Quotes")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Quotes {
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
        options: impl Into<Option<QuotesListOptions>>,
    ) -> crate::api::Call<crate::models::QuoteList> {
        let QuotesListOptions {
            customer,
            status,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/quotes")
            .with_optional_query_param("customer", customer)
            .with_optional_exploded_query_param("status", status)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List quotes
    ///
    /// The tenant's quotes, newest first unless `order=asc`, without what is read on a single one
    /// (charges, add-ons, coupons, minimum, schedule, term, signatures, totals).
    ///
    /// `GET /api/v2/quotes`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Quote`](crate::models::Quote) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<QuotesListOptions>>,
    ) -> crate::api::PageCall<crate::models::QuoteList, crate::models::Quote> {
        static WALK: crate::api::pagination::Walk<QuotesListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: QuotesListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::QUOTES_LIST,
            call,
        )
    }

    /// Create a quote
    ///
    /// A draft quote for the customer (its id or its external id) on a published version of a plan
    /// (by code or id), named as `POST /subscriptions` names a purchase: its option, seat counts,
    /// levels, price overrides, own charges, add-ons and coupons, and its price schedule (`phases`)
    /// and contract `term` (Enterprise). A quote is in its plan's currency; of a plan that bills
    /// nothing, in its customer's currency, else the tenant's.
    ///
    /// `POST /api/v2/quotes`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_quote: crate::models::CreateQuote,
        options: impl Into<Option<QuotesCreateOptions>>,
    ) -> crate::api::Call<crate::models::Quote> {
        let QuotesCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/quotes")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_quote)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a quote
    ///
    /// Whole: its charges as plans render theirs, add-ons, coupons, minimum, price schedule and
    /// term, signers and signatures, totals, and the subscription it converted to or why its
    /// conversion failed.
    ///
    /// `GET /api/v2/quotes/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::Quote> {
        crate::request::Request::new(http::Method::GET, "/api/v2/quotes/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Replace a quote
    ///
    /// A draft, or a pending quote nobody signed, written whole again as on create: what the body
    /// leaves out is cleared, but `payment_methods` (kept unless sent, `null` clears them). Its number
    /// is kept unless one is sent. What the API does not write is kept: the document's presentation
    /// set in the dashboard (template, cover, attachments, display options, consent text), the
    /// descriptions, order, discounts and usage examples of the charges still quoted, the charges
    /// whose product its conversion makes, the invoice threshold and the resource. A pending quote is
    /// checked as when it was sent (its payment schedule and volume agreement as sent), and with
    /// advanced quoting records a revision.
    ///
    /// `PUT /api/v2/quotes/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id: &str,
        create_quote: crate::models::CreateQuote,
    ) -> crate::api::Call<crate::models::Quote> {
        crate::request::Request::new(http::Method::PUT, "/api/v2/quotes/{id}")
            .with_path_param("id", id)
            .with_body_param(create_quote)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Accept a quote
    ///
    /// Records that a pending quote was accepted for the customer outside the portal (signed on
    /// paper, in another signing tool): a signature in the name of `name`, the signatures still
    /// missing (other recipients, countersigners) no longer awaited. Who recorded it is kept with the
    /// quote's evidence. A quote created with `create_subscription_on_acceptance` then converts on
    /// its own; another converts with `POST /api/v2/quotes/{id}/convert`.
    ///
    /// `POST /api/v2/quotes/{id}/accept`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn accept(
        &self,
        id: &str,
        accept_quote: crate::models::AcceptQuote,
        options: impl Into<Option<QuotesAcceptOptions>>,
    ) -> crate::api::Call<crate::models::Quote> {
        let QuotesAcceptOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/quotes/{id}/accept")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(accept_quote)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Cancel a quote
    ///
    /// A draft or pending quote withdrawn: it can no longer be signed. The reason is sent with its
    /// `quote.cancelled` event.
    ///
    /// `POST /api/v2/quotes/{id}/cancel`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn cancel(
        &self,
        id: &str,
        cancel_quote: crate::models::CancelQuote,
        options: impl Into<Option<QuotesCancelOptions>>,
    ) -> crate::api::Call<crate::models::Quote> {
        let QuotesCancelOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/quotes/{id}/cancel")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(cancel_quote)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Convert a quote
    ///
    /// Creates the subscription an accepted quote sells, as it was accepted; the quote then names it
    /// in `subscription`. A quote converts once: one created with `create_subscription_on_acceptance`
    /// converts on its own on acceptance.
    ///
    /// `POST /api/v2/quotes/{id}/convert`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn convert(
        &self,
        id: &str,
        options: impl Into<Option<QuotesConvertOptions>>,
    ) -> crate::api::Call<crate::models::Quote> {
        let QuotesConvertOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/quotes/{id}/convert")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Duplicate a quote
    ///
    /// A new draft selling what the quote sells, and how (its lines, schedule, term, signers and
    /// texts), without its number, signatures, sending or conversion; for another `customer` when
    /// one is named, its recipients then left out.
    ///
    /// `POST /api/v2/quotes/{id}/duplicate`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn duplicate(
        &self,
        id: &str,
        duplicate_quote: crate::models::DuplicateQuote,
        options: impl Into<Option<QuotesDuplicateOptions>>,
    ) -> crate::api::Call<crate::models::Quote> {
        let QuotesDuplicateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/quotes/{id}/duplicate")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(duplicate_quote)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Send a quote
    ///
    /// Publishes a draft (checked as it will convert, and approved when an approval rule asks it)
    /// and emails each recipient and manual countersigner their signing link, or only `recipient`.
    /// Answers the quote and the signing link of each signer emailed.
    ///
    /// `POST /api/v2/quotes/{id}/send`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn send(
        &self,
        id: &str,
        send_quote: crate::models::SendQuote,
        options: impl Into<Option<QuotesSendOptions>>,
    ) -> crate::api::Call<crate::models::SentQuote> {
        let QuotesSendOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/quotes/{id}/send")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(send_quote)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
