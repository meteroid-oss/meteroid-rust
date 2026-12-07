// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Credits::list_ledger`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreditsListLedgerOptions {
    /// The ledger of this currency (ISO 4217); the customer's by default.
    pub currency: Option<String>,
    /// The ledger of this credit unit (its code) instead; excludes `currency`.
    pub credit_unit: Option<String>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl CreditsListLedgerOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            currency: None,
            credit_unit: None,
            limit: None,
            after: None,
        }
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

    /// Sets the `credit_unit` query parameter.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<String>) -> Self {
        self.credit_unit = Some(credit_unit.into());
        self
    }

    /// Sets the `credit_unit` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_credit_unit(mut self, credit_unit: Option<String>) -> Self {
        self.credit_unit = credit_unit;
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
}

/// Query and header parameters of [`Credits::create_top_up`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct CreditsCreateTopUpOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl CreditsCreateTopUpOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The credits API, from the client's
/// [`credits`](crate::api::Meteroid::credits).
#[derive(Clone)]
pub struct Credits {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Credits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Credits")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Credits {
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

    /// The grants API, with the options of this one.
    #[must_use]
    pub fn grants(&self) -> super::CreditsGrants {
        super::CreditsGrants::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The wallets API, with the options of this one.
    #[must_use]
    pub fn wallets(&self) -> super::CreditsWallets {
        super::CreditsWallets::new(self.cfg.clone()).with_options(self.options.clone())
    }

    fn list_ledger_request(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CreditsListLedgerOptions>>,
    ) -> crate::api::Call<crate::models::LedgerEntryList> {
        let CreditsListLedgerOptions {
            currency,
            credit_unit,
            limit,
            after,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/credit-ledger",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("currency", currency)
        .with_optional_query_param("credit_unit", credit_unit)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's credit ledger
    ///
    /// Every movement of the customer's credit in one currency or credit unit, newest first (by when
    /// it took effect, then when it was recorded), with the credit on account after it. Paged by
    /// cursor: a movement recorded meanwhile with an earlier date shows on the page its date puts it
    /// on, and no page skips or repeats one.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/credit-ledger`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`LedgerEntry`](crate::models::LedgerEntry) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_ledger(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CreditsListLedgerOptions>>,
    ) -> crate::api::PageCall<crate::models::LedgerEntryList, crate::models::LedgerEntry> {
        static WALK: crate::api::pagination::Walk<CreditsListLedgerOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call = move |options: CreditsListLedgerOptions| {
            this.list_ledger_request(&id_or_external_id, options)
        };
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CREDITS_LIST_LEDGER,
            call,
        )
    }

    /// Top up a wallet
    ///
    /// Sells credit: `charge` bills a saved payment method now (or answers a `checkout_url` without
    /// one), `send_invoice` grants it once the invoice is paid. Credit pays usage from when it takes
    /// effect: usage of a period that ended before it, back-billed later, stays due (back-billed fixed
    /// fees are paid). An `Idempotency-Key` is required. A credit unit is sold once it has a `product`
    /// (`PATCH /api/v2/credit-units/{id_or_code}`).
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/top-ups`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 402, 403, 404, 409, 422, 429, 500, 503).
    pub fn create_top_up(
        &self,
        id_or_external_id: &str,
        create_top_up: crate::models::CreateTopUp,
        options: CreditsCreateTopUpOptions,
    ) -> crate::api::Call<crate::models::TopUp> {
        let CreditsCreateTopUpOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/top-ups",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(create_top_up)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
