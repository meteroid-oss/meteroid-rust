// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsPlanChange::create`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsPlanChangeCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsPlanChangeCreateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The subscriptions plan change API, from
/// [`Subscriptions::plan_change`](crate::api::Subscriptions::plan_change).
#[derive(Clone)]
pub struct SubscriptionsPlanChange {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsPlanChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsPlanChange")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsPlanChange {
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

    /// Change the plan
    ///
    /// Moves the subscription to another plan, option or version. Seat counts and levels on the new
    /// plan default to those held. An `Idempotency-Key` is required. Which `when` each direction takes:
    ///
    /// - `upgrade` or `lateral`: `immediate` (prorated) or `period_end`.
    /// - `downgrade` (any fixed fee, credit pack or billing period lower or dropped, or a plan billing
    ///   nothing): `period_end` only; `immediate` answers 422 `when_refused`. From a plan billing
    ///   nothing to one that bills is always an `upgrade`.
    /// - Under a minimum commitment, any direction: `period_end` only.
    /// - On a given date: a phase from that date (`POST …/timeline`, Enterprise), not a `when`.
    ///
    /// The preview answers the `direction` before the change is sent.
    ///
    /// With `checkout`, an immediate upgrade the customer can pay online is sold at a checkout: the
    /// answer is `checkout_required` with the checkout's `url`, and the change is made once paid.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/plan-change`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        id_or_external_id: &str,
        change_plan: crate::models::ChangePlan,
        options: SubscriptionsPlanChangeCreateOptions,
    ) -> crate::api::Call<crate::models::ChangeResult> {
        let SubscriptionsPlanChangeCreateOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/plan-change",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(change_plan)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview a plan change
    ///
    /// What moving to another plan (or option, or version) would bill and leave, nothing written.
    /// `direction` and `when` read as on `change_plan`: a downgrade is `period_end` only.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/plan-change/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn preview(
        &self,
        id_or_external_id: &str,
        change_plan: crate::models::ChangePlan,
    ) -> crate::api::Call<crate::models::ChangePreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/plan-change/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(change_plan)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
