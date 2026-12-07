// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsQuantities::update`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsQuantitiesUpdateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsQuantitiesUpdateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The subscriptions quantities API, from
/// [`Subscriptions::quantities`](crate::api::Subscriptions::quantities).
#[derive(Clone)]
pub struct SubscriptionsQuantities {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsQuantities {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsQuantities")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsQuantities {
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

    /// Change a seat count
    ///
    /// Sets (`set`) or changes (`delta`) the count, per the quantity's policies: an immediate
    /// increase is prorated and invoiced; a decrease waits for the period's end unless the quantity
    /// gives unused time back. With `activation: on_payment`, an increase applies once its invoice
    /// is paid: the answer is `pending_payment`, the invoice in `awaiting_payment`.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/quantities/{quantity}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        quantity: &str,
        change_quantity: crate::models::ChangeQuantity,
        options: SubscriptionsQuantitiesUpdateOptions,
    ) -> crate::api::Call<crate::models::ChangeResult> {
        let SubscriptionsQuantitiesUpdateOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/quantities/{quantity}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("quantity", quantity)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(change_quantity)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview a seat change
    ///
    /// What a `set` or `delta` of the count would bill, nothing written: the prorated invoice of an
    /// immediate increase, and the subscription after, with its new count and MRR. The count is
    /// checked against the charge's bounds. With `activation: on_payment`, the invoice is the one
    /// the increase waits on.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/quantities/{quantity}/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn preview(
        &self,
        id_or_external_id: &str,
        quantity: &str,
        change_quantity: crate::models::ChangeQuantity,
    ) -> crate::api::Call<crate::models::ChangePreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/quantities/{quantity}/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("quantity", quantity)
        .with_body_param(change_quantity)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
