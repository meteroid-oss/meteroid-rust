// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsAmendments::create`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsAmendmentsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsAmendmentsCreateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The subscriptions amendments API, from
/// [`Subscriptions::amendments`](crate::api::Subscriptions::amendments).
#[derive(Clone)]
pub struct SubscriptionsAmendments {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsAmendments {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsAmendments")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsAmendments {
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

    /// Amend a subscription
    ///
    /// Changes its charges and add-ons without changing its plan: charges added (each with one price
    /// in the subscription's currency), repriced (`edit`) or removed by product code; add-ons added,
    /// held at another quantity or removed by code. `immediate` (prorated) or at `period_end`. An
    /// immediate change's adjustment invoice carries no coupon: coupons discount period invoices only.
    /// An `Idempotency-Key` is required.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/amendments`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        id_or_external_id: &str,
        amend_subscription: crate::models::AmendSubscription,
        options: SubscriptionsAmendmentsCreateOptions,
    ) -> crate::api::Call<crate::models::ChangeResult> {
        let SubscriptionsAmendmentsCreateOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/amendments",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(amend_subscription)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview an amendment
    ///
    /// What changing the subscription's charges and add-ons would bill and leave, nothing written:
    /// the documents it issues and the subscription after it. `when` is required, `immediate` or
    /// `period_end`. A charge selling credit is refused (`403 feature_not_available`) unless the
    /// organization's plan includes credit pricing. No `Idempotency-Key` is taken.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/amendments/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn preview(
        &self,
        id_or_external_id: &str,
        amend_subscription: crate::models::AmendSubscription,
    ) -> crate::api::Call<crate::models::ChangePreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/amendments/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(amend_subscription)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
