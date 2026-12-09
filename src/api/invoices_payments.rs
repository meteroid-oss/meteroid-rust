// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`InvoicesPayments::create`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct InvoicesPaymentsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl InvoicesPaymentsCreateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`InvoicesPayments::reverse`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct InvoicesPaymentsReverseOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl InvoicesPaymentsReverseOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The invoices payments API, from
/// [`Invoices::payments`](crate::api::Invoices::payments).
#[derive(Clone)]
pub struct InvoicesPayments {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for InvoicesPayments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InvoicesPayments")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl InvoicesPayments {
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

    /// Record a payment
    ///
    /// Records a payment received outside Meteroid, in part or in whole: paying what is due makes
    /// the invoice paid. A written-off invoice takes it too: it is `finalized` again, collected as
    /// before it was written off. An `Idempotency-Key` is required: a retry never records it twice.
    ///
    /// `POST /api/v2/invoices/{id}/payments`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        id: &str,
        record_payment: crate::models::RecordPayment,
        options: InvoicesPaymentsCreateOptions,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesPaymentsCreateOptions { idempotency_key } = options;

        crate::request::Request::new(http::Method::POST, "/api/v2/invoices/{id}/payments")
            .with_path_param("id", id)
            .with_header_param("Idempotency-Key", &idempotency_key)
            .with_body_param(record_payment)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Reverse a payment
    ///
    /// Records that a payment recorded by hand was clawed back in whole (returned, charged back…).
    /// An `Idempotency-Key` is required.
    ///
    /// `POST /api/v2/invoices/{id}/payments/{payment_id}/reverse`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn reverse(
        &self,
        id: &str,
        payment_id: &str,
        reverse_payment: crate::models::ReversePayment,
        options: InvoicesPaymentsReverseOptions,
    ) -> crate::api::Call<crate::models::Invoice> {
        let InvoicesPaymentsReverseOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/invoices/{id}/payments/{payment_id}/reverse",
        )
        .with_path_param("id", id)
        .with_path_param("payment_id", payment_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(reverse_payment)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
